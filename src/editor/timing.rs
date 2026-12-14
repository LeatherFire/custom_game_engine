//! Synchronous diagnostics for the offscreen editor benchmark only.
//! Interactive rendering never allocates these resources or waits for results.
use std::{sync::mpsc, time::Duration};
use wgpu::*;

const BYTES: u64 = 2 * QUERY_SIZE as u64;

struct Gpu {
    queries: QuerySet,
    resolved: Buffer,
    readback: Buffer,
}

pub struct Timing {
    gpu: Option<Gpu>,
    cpu_ms: Vec<f64>,
    gpu_ms: Vec<f64>,
}

impl Timing {
    pub fn new(device: &Device) -> Self {
        let buffer = |usage| {
            device.create_buffer(&BufferDescriptor {
                label: Some("Panel timing"),
                size: BYTES,
                usage,
                mapped_at_creation: false,
            })
        };
        let gpu = device
            .features()
            .contains(Features::TIMESTAMP_QUERY)
            .then(|| Gpu {
                queries: device.create_query_set(&QuerySetDescriptor {
                    label: Some("Panel pass"),
                    ty: QueryType::Timestamp,
                    count: 2,
                }),
                resolved: buffer(BufferUsages::QUERY_RESOLVE | BufferUsages::COPY_SRC),
                readback: buffer(BufferUsages::COPY_DST | BufferUsages::MAP_READ),
            });
        Self {
            gpu,
            cpu_ms: Vec::new(),
            gpu_ms: Vec::new(),
        }
    }

    pub fn writes(&self) -> Option<RenderPassTimestampWrites<'_>> {
        Some(RenderPassTimestampWrites {
            query_set: &self.gpu.as_ref()?.queries,
            beginning_of_pass_write_index: Some(0),
            end_of_pass_write_index: Some(1),
        })
    }

    /// Call once after submitting a measured panel pass. The CPU duration
    /// ends at submission and excludes both waits and the counter readback.
    pub fn sample(&mut self, device: &Device, queue: &Queue, cpu: Duration) -> Result<(), String> {
        self.cpu_ms.push(cpu.as_secs_f64() * 1000.);
        let Some(gpu) = &self.gpu else { return Ok(()) };
        // Resolving before completion races the last Metal fragment timestamp.
        device.poll(PollType::Wait).map_err(|e| e.to_string())?;
        let mut encoder = device.create_command_encoder(&Default::default());
        encoder.resolve_query_set(&gpu.queries, 0..2, &gpu.resolved, 0);
        encoder.copy_buffer_to_buffer(&gpu.resolved, 0, &gpu.readback, 0, BYTES);
        queue.submit([encoder.finish()]);

        let (tx, rx) = mpsc::channel();
        let slice = gpu.readback.slice(..);
        slice.map_async(MapMode::Read, move |result| {
            let _ = tx.send(result);
        });
        device.poll(PollType::Wait).map_err(|e| e.to_string())?;
        rx.recv()
            .map_err(|e| e.to_string())?
            .map_err(|e| e.to_string())?;
        let [start, end] = bytemuck::pod_read_unaligned::<[u64; 2]>(&slice.get_mapped_range());
        gpu.readback.unmap();
        let period = f64::from(queue.get_timestamp_period());
        if start > 0 && end > start && end != u64::MAX && period.is_finite() && period > 0. {
            self.gpu_ms.push((end - start) as f64 * period * 1e-6);
        }
        Ok(())
    }

    pub fn report(&self) -> String {
        format!(
            "{} {}",
            summary("panel_cpu", &self.cpu_ms),
            summary("panel_gpu", &self.gpu_ms)
        )
    }
}

fn summary(label: &str, values: &[f64]) -> String {
    let n = values.len();
    if n == 0 {
        return format!("{label}=unavailable");
    }
    let mean = values.iter().sum::<f64>() / n as f64;
    let rank = (95 * n).div_ceil(100) - 1;
    let p95 = *values
        .to_vec()
        .select_nth_unstable_by(rank, f64::total_cmp)
        .1;
    format!("{label}_n={n} {label}_mean_ms={mean:.4} {label}_p95_ms={p95:.4}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_valid_count_and_nearest_rank_or_unavailable() {
        let ms: Vec<_> = (1..=20).rev().map(f64::from).collect();
        assert_eq!(
            summary("cpu", &ms),
            "cpu_n=20 cpu_mean_ms=10.5000 cpu_p95_ms=19.0000"
        );
        assert_eq!(summary("gpu", &[]), "gpu=unavailable");
    }
}
