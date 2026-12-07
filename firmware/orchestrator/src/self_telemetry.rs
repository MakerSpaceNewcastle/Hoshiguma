//! Produces data points for the peripheral controller itself.
//!
//! Sent at a 1 minute interval:
//! - firmware Git revision
//! - boot reason
//! - uptime
//! - wall time
//! - number of data points discarded due to formatting failures
//! - number of data points discarded due to buffer capacity

use crate::telemetry::queue_telemetry_data_point;
use core::sync::atomic::Ordering;
use embassy_time::{Duration, Instant, Ticker};
use hoshiguma_common::telemetry::{emit_prometheus_state_set, format_prometheus_line};
use portable_atomic::AtomicUsize;

pub(crate) static DATA_POINTS_DISCARDED_FORMAT_FAIL: AtomicUsize = AtomicUsize::new(0);
pub(crate) static DATA_POINTS_DISCARDED_QUEUE_FULL: AtomicUsize = AtomicUsize::new(0);
pub(crate) static DATA_POINTS_DISCARDED_TX_FAIL: AtomicUsize = AtomicUsize::new(0);

#[embassy_executor::task]
pub(crate) async fn task() {
    #[cfg(feature = "trace")]
    crate::trace::name_task("self telemetry").await;

    let mut tick = Ticker::every(Duration::from_secs(60));

    loop {
        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "device_git_revision_info{{device=\"orchestrator\",revision=\"{}\"}} 1",
                git_version::git_version!()
            ),
            None,
        ));

        emit_prometheus_state_set(crate::boot_reason(), |reason, active| {
            queue_telemetry_data_point(format_prometheus_line(
                format_args!(
                    "device_boot_reason{{device=\"orchestrator\",reason=\"{reason}\"}} {active}"
                ),
                None,
            ));
        });

        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "device_uptime_seconds{{device=\"orchestrator\"}} {}",
                (Instant::now().as_millis() as f64) / 1000.0
            ),
            None,
        ));

        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "device_wall_time_seconds{{device=\"orchestrator\"}} {}",
                crate::wall_time::now().unwrap_or_default().timestamp()
            ),
            None,
        ));

        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "orchestrator_data_points_discarded_total{{reason=\"format_error\"}} {}",
                DATA_POINTS_DISCARDED_FORMAT_FAIL.load(Ordering::Relaxed)
            ),
            None,
        ));

        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "orchestrator_data_points_discarded_total{{reason=\"queue_full\"}} {}",
                DATA_POINTS_DISCARDED_QUEUE_FULL.load(Ordering::Relaxed)
            ),
            None,
        ));

        queue_telemetry_data_point(format_prometheus_line(
            format_args!(
                "orchestrator_data_points_discarded_total{{reason=\"tx_fail\"}} {}",
                DATA_POINTS_DISCARDED_TX_FAIL.load(Ordering::Relaxed)
            ),
            None,
        ));

        tick.next().await;
    }
}
