//! A bounded resident sample. No filesystem access or decoding on the audio callback.
use kira::{Frame, sound::static_sound::StaticSoundData};
use std::sync::Arc;

pub(super) const LIMIT: usize = 16 * 1024 * 1024;

fn word(b: &[u8]) -> u16 {
    u16::from_le_bytes([b[0], b[1]])
}
fn size(b: &[u8]) -> usize {
    u32::from_le_bytes(b[..4].try_into().unwrap()) as usize
}

pub(super) fn decode(bytes: &[u8]) -> Result<StaticSoundData, String> {
    if bytes.len() < 12
        || bytes.len() > LIMIT
        || &bytes[..4] != b"RIFF"
        || &bytes[8..12] != b"WAVE"
        || size(&bytes[4..]) != bytes.len() - 8
    {
        return Err("Expected a RIFF/WAVE file up to 16 MiB".into());
    }
    let (mut format, mut data) = (None, None);
    let mut chunks = &bytes[12..];
    while !chunks.is_empty() {
        let (header, rest) = chunks.split_at_checked(8).ok_or("Truncated WAV header")?;
        let n = size(&header[4..]);
        let (body, tail) = rest.split_at_checked(n).ok_or("Truncated WAV chunk")?;
        match &header[..4] {
            b"fmt " if format.is_none() => format = Some(body),
            b"data" if data.is_none() => data = Some(body),
            b"fmt " | b"data" => return Err("Duplicate WAV chunk".into()),
            _ => {}
        }
        chunks = tail.get(n % 2..).ok_or("Missing WAV padding")?;
    }
    let fmt = format
        .filter(|f| f.len() >= 16)
        .ok_or("Missing WAV format")?;
    let data = data.ok_or("Missing WAV samples")?;
    let channels = word(&fmt[2..]);
    let rate = size(&fmt[4..]);
    if word(fmt) != 1
        || !matches!(channels, 1 | 2)
        || word(&fmt[14..]) != 16
        || word(&fmt[12..]) != channels * 2
        || !(8000..=96000).contains(&rate)
        || size(&fmt[8..]) != rate * channels as usize * 2
    {
        return Err("Expected mono or stereo PCM16 WAV at 8–96 kHz".into());
    }
    let stride = channels as usize * 2;
    if data.is_empty() || !data.len().is_multiple_of(stride) {
        return Err("Incomplete WAV frames".into());
    }
    let sample = |x: &[u8]| f32::from(i16::from_le_bytes([x[0], x[1]])) / 32768.;
    let frames = data
        .chunks_exact(stride)
        .map(|x| Frame::new(sample(x), sample(&x[stride - 2..])))
        .collect::<Arc<[_]>>();
    Ok(StaticSoundData {
        frames,
        sample_rate: rate as u32,
        settings: Default::default(),
        slice: None,
    })
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read(path: &str) -> Result<StaticSoundData, String> {
    read_at(std::path::Path::new("."), path)
}

#[cfg(not(target_arch = "wasm32"))]
pub(super) fn read_at(base: &std::path::Path, path: &str) -> Result<StaticSoundData, String> {
    use std::{fs::File, io::Read};
    let root = base
        .join("assets")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let source = base.join(path).canonicalize().map_err(|e| e.to_string())?;
    if !source.starts_with(root) || !source.is_file() {
        return Err("WAV outside the asset folder".into());
    }
    let mut bytes = Vec::new();
    File::open(source)
        .and_then(|f| f.take(LIMIT as u64 + 1).read_to_end(&mut bytes))
        .map_err(|e| e.to_string())?;
    decode(&bytes)
}
