use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::Instant;

use core_affinity::CoreId;

use crate::primes::PrimeFinder;

pub const INITIAL_N: usize = 100;
pub const Y_JUMP_FRACTION: f64 = 0.05;
pub const TARGET_SECS: f64 = 1.0;
pub const TARGET_TOLERANCE: f64 = 0.01;
pub const CONTROLLER_SAMPLES: usize = 25;

pub struct DataPoint {
    pub n: usize,
    pub v: u128,
    pub elapsed_secs: f64,
}

#[allow(
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::cast_possible_truncation
)]
pub fn run_worker(finder: Box<dyn PrimeFinder>, tx: mpsc::Sender<DataPoint>) {
    let mut n = INITIAL_N;
    let mut stride = 1_usize;
    let mut prev_n: Option<usize> = None;
    let mut prev_elapsed: Option<f64> = None;
    let mut prev_send_time: Option<Instant> = None;
    let mut in_controller = false;
    let mut controller_done = 0_usize;
    let mut anchor_n: Option<usize> = None;
    let mut anchor_elapsed: Option<f64> = None;

    loop {
        let start = Instant::now();
        let v = finder.nth_prime(n);
        let elapsed = start.elapsed().as_secs_f64();

        if !in_controller && let (Some(prev), Some(prev_time)) = (prev_elapsed, prev_send_time) {
            let real_dt = prev_time.elapsed().as_secs_f64();
            let target = Y_JUMP_FRACTION * real_dt;
            let y_jump = elapsed - prev;
            if y_jump < target {
                stride = ((stride as f64 * 1.5) as usize).max(stride + 1);
            } else if y_jump > target {
                stride = (stride / 10 * 8).max(1);
            }
        }

        tx.send(DataPoint {
            n,
            v,
            elapsed_secs: elapsed,
        })
        .unwrap();

        let cur_n = n;
        let cur_elapsed = elapsed;

        if in_controller {
            controller_done += 1;
            if (cur_elapsed - TARGET_SECS).abs() <= TARGET_TOLERANCE
                || controller_done >= CONTROLLER_SAMPLES
            {
                break;
            }
        } else if elapsed >= TARGET_SECS {
            in_controller = true;
        }

        let next_n = if in_controller {
            // Secant step toward elapsed = TARGET_SECS, anchored against the sample
            // that first crossed the target (or the last stride sample on the very
            // first controller step). Anchoring against a distant point keeps dn
            // large so that timing noise on adjacent controller samples cannot
            // dominate the slope ratio and let the controller oscillate.
            let (n0, e0) = match (anchor_n, anchor_elapsed) {
                (Some(an), Some(ae)) => (an as f64, ae),
                _ => match (prev_n, prev_elapsed) {
                    (Some(pn), Some(pe)) => (pn as f64, pe),
                    _ => (0.0, 0.0),
                },
            };
            let dn = cur_n as f64 - n0;
            let de = cur_elapsed - e0;
            let local_slope = de / dn;
            // Fall back to the origin-anchored slope if the local slope is degenerate
            // or has the wrong sign — both indicate noise has overwhelmed signal.
            let slope = if dn.abs() > 0.5 && local_slope > 0.0 {
                local_slope
            } else {
                cur_elapsed / (cur_n as f64).max(1.0)
            };
            let raw_delta = (TARGET_SECS - cur_elapsed) / slope.max(1e-9);
            let max_delta = (cur_n as f64) * 0.5;
            let delta = raw_delta.clamp(-max_delta, max_delta);
            (((cur_n as f64) + delta).round() as i64).max(1) as usize
        } else {
            cur_n.saturating_add(stride)
        };

        // Freeze the secant anchor at the entry sample so subsequent controller
        // iterations all measure slope across the same wide baseline.
        if in_controller && anchor_n.is_none() {
            anchor_n = Some(cur_n);
            anchor_elapsed = Some(cur_elapsed);
        }

        prev_n = Some(cur_n);
        prev_elapsed = Some(cur_elapsed);
        prev_send_time = Some(Instant::now());
        n = next_n;
    }
}

pub fn spawn_worker(
    finder: Box<dyn PrimeFinder>,
    tx: mpsc::Sender<DataPoint>,
    core_id: CoreId,
) -> JoinHandle<()> {
    std::thread::spawn(move || {
        if !core_affinity::set_for_current(core_id) {
            panic!("Failed to set core affinity for core {core_id:?}");
        }
        run_worker(finder, tx)
    })
}
