//! A request occupies one slot until its result reaches the renderer,
//! including time spent waiting for a free GPU upload budget.
use super::policy::COUNT;

const LIMIT: usize = 6;
const BYTES: usize = 8 + 65 * 65 * 32;
type Reply = (usize, Vec<u8>);

fn path(id: usize) -> String {
    format!("assets/nature/valley/{id:02}.lum")
}

#[cfg(not(target_arch = "wasm32"))]
use std::sync::mpsc::{Receiver, SyncSender, TrySendError, sync_channel};

#[cfg(not(target_arch = "wasm32"))]
pub(super) struct Loader {
    requests: SyncSender<usize>,
    replies: Receiver<Reply>,
    pending: Vec<usize>,
}

#[cfg(not(target_arch = "wasm32"))]
impl Loader {
    pub(super) fn new() -> Self {
        use std::io::Read;

        fn read(id: usize) -> std::io::Result<Vec<u8>> {
            let mut file = std::fs::File::open(path(id))?;
            let mut bytes = vec![0; BYTES];
            file.read_exact(&mut bytes)?;
            if file.read(&mut [0])? != 0 {
                return Ok(Vec::new());
            }
            Ok(bytes)
        }

        let (requests, jobs) = sync_channel(LIMIT);
        let (done, replies) = sync_channel(LIMIT);
        // Dropping the loader closes both channels. The worker can finish
        // a read and exit without a blocking join on the render thread.
        let _ = std::thread::Builder::new()
            .name("luma-terrain".into())
            .spawn(move || {
                while let Ok(id) = jobs.recv() {
                    if done.send((id, read(id).unwrap_or_default())).is_err() {
                        break;
                    }
                }
            });
        Self {
            requests,
            replies,
            pending: Vec::with_capacity(LIMIT),
        }
    }

    pub(super) fn request(&mut self, id: usize) -> bool {
        if id >= COUNT || self.pending.len() >= LIMIT || self.pending.contains(&id) {
            return false;
        }
        if matches!(self.requests.try_send(id), Err(TrySendError::Full(_))) {
            return false;
        }
        // A worker startup failure disconnects the channel. Report the
        // failed request via poll() just like a missing file.
        self.pending.push(id);
        true
    }

    pub(super) fn poll(&mut self) -> Option<Reply> {
        match self.replies.try_recv() {
            Ok((id, bytes)) => {
                self.pending.retain(|&p| p != id);
                Some((id, bytes))
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => None,
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.pending.pop().map(|id| (id, Vec::new()))
            }
        }
    }
}

#[cfg(target_arch = "wasm32")]
pub(super) type Loader = WebLoader;

#[cfg(any(target_arch = "wasm32", test))]
#[derive(Default)]
pub(super) struct WebLoader {
    queued: std::collections::VecDeque<usize>,
    fetching: Vec<(usize, String)>,
    ready: std::collections::VecDeque<Reply>,
}

#[cfg(any(target_arch = "wasm32", test))]
impl WebLoader {
    pub(super) fn new() -> Self {
        Self::default()
    }

    pub(super) fn request(&mut self, id: usize) -> bool {
        if id >= COUNT
            || self.queued.len() + self.fetching.len() + self.ready.len() >= LIMIT
            || self.queued.contains(&id)
            || self.fetching.iter().any(|(p, _)| *p == id)
            || self.ready.iter().any(|(p, _)| *p == id)
        {
            return false;
        }
        self.queued.push_back(id);
        true
    }

    pub(super) fn next_region(&mut self) -> String {
        let Some(id) = self.queued.pop_front() else {
            return String::new();
        };
        let name = path(id);
        self.fetching.push((id, name.clone()));
        name
    }

    pub(super) fn provide_region(&mut self, name: &str, bytes: Vec<u8>) {
        let Some(index) = self.fetching.iter().position(|(_, p)| p == name) else {
            return;
        };
        let (id, _) = self.fetching.swap_remove(index);
        let bytes = if bytes.len() == BYTES {
            bytes
        } else {
            Vec::new()
        };
        self.ready.push_back((id, bytes));
    }

    pub(super) fn poll(&mut self) -> Option<Reply> {
        self.ready.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_requested_regions_can_complete_and_each_result_uses_one_slot() {
        let mut loader = WebLoader::new();
        assert!(!loader.request(COUNT));
        assert!(loader.request(1));
        assert!(!loader.request(1));
        loader.provide_region(&path(1), Vec::new());
        assert!(loader.poll().is_none());
        assert_eq!(loader.next_region(), "assets/nature/valley/01.lum");
        assert!(!loader.request(1));
        for id in 2..=LIMIT {
            assert!(loader.request(id));
        }
        let second = loader.next_region();
        loader.provide_region("assets/nature/valley/1.lum", Vec::new());
        assert!(loader.poll().is_none());
        loader.provide_region(&second, vec![7; BYTES]);
        loader.provide_region(&second, Vec::new());
        loader.provide_region(&path(1), vec![0; BYTES - 1]);
        assert!(!loader.request(0));
        assert_eq!(loader.poll(), Some((2, vec![7; BYTES])));
        assert!(!loader.request(1));
        assert_eq!(loader.poll(), Some((1, Vec::new())));
        assert!(loader.poll().is_none());
        assert!(loader.request(1));
        for id in 3..=LIMIT {
            assert_eq!(loader.next_region(), path(id));
        }
        assert_eq!(loader.next_region(), path(1));
        assert!(loader.next_region().is_empty());
    }
}
