//! Produces data points for the telemetry module itself.
//!
//! Sent on boot:
//! - firmware Git revision
//! - boot reason
//!
//! Sent at a 1 minute interval:
//! - uptime
//! - wall time
//! - data points inserted into buffer
//! - data points discarded due to buffer overflow
//! - data submission success counter
//! - data submission failure counter

use crate::telemetry_tx::TELEMETRY_TX;
use core::sync::atomic::Ordering;
use defmt::warn;
use embassy_time::{Instant, Timer};
use hoshiguma_api::telemetry_bridge::FormattedTelemetryDataPoint;
use hoshiguma_common::telemetry::{emit_prometheus_state_set, format_prometheus_line};
use portable_atomic::AtomicUsize;

pub(crate) static DATA_POINTS_ACCEPTED: AtomicUsize = AtomicUsize::new(0);
pub(crate) static DATA_POINTS_DISCARDED: AtomicUsize = AtomicUsize::new(0);

pub(crate) static TELEGRAF_SUBMIT_SUCCESS: AtomicUsize = AtomicUsize::new(0);
pub(crate) static TELEGRAF_SUBMIT_FAIL: AtomicUsize = AtomicUsize::new(0);

#[embassy_executor::task]
pub(crate) async fn task() {
    let telem_tx = TELEMETRY_TX.publisher().unwrap();

    macro_rules! publish_datapoint {
        ($datapoint:expr) => {
            match $datapoint {
                Ok(line) => {
                    telem_tx.publish_immediate(FormattedTelemetryDataPoint(line));
                }
                Err(_) => {
                    warn!("Failed to format data point");
                }
            };
        };
    }

    // Send data points that only change on boot
    {
        publish_datapoint!(format_prometheus_line(
            format_args!(
                "device_git_revision_info{{device=\"telemetry_bridge\",revision=\"{}\"}} 1",
                git_version::git_version!()
            ),
            None,
        ));

        emit_prometheus_state_set(crate::boot_reason(), |reason, active| {
            publish_datapoint!(format_prometheus_line(
                format_args!(
                    "device_boot_reason{{device=\"telemetry_bridge\",reason=\"{reason}\"}} {active}"
                ),
                None,
            ));
        });
    }

    loop {
        publish_datapoint!(format_prometheus_line(
            format_args!(
                "device_uptime_seconds{{device=\"telemetry_bridge\"}} {}",
                (Instant::now().as_millis() as f64) / 1000.0
            ),
            None,
        ));

        publish_datapoint!(format_prometheus_line(
            format_args!(
                "device_wall_time_seconds{{device=\"telemetry_bridge\"}} {}",
                crate::wall_time::now().unwrap_or_default().timestamp()
            ),
            None,
        ));

        publish_datapoint!(format_prometheus_line(
            format_args!(
                "telemetry_bridge_data_points_total{{state=\"accepted\"}} {}",
                DATA_POINTS_ACCEPTED.load(Ordering::Relaxed)
            ),
            None
        ));

        publish_datapoint!(format_prometheus_line(
            format_args!(
                "telemetry_bridge_data_points_total{{state=\"discarded\"}} {}",
                DATA_POINTS_DISCARDED.load(Ordering::Relaxed),
            ),
            None
        ));

        publish_datapoint!(format_prometheus_line(
            format_args!(
                "telemetry_bridge_data_submissions_total{{result=\"success\"}} {}",
                TELEGRAF_SUBMIT_SUCCESS.load(Ordering::Relaxed),
            ),
            None
        ));

        publish_datapoint!(format_prometheus_line(
            format_args!(
                "telemetry_bridge_data_submissions_total{{result=\"fail\"}} {}",
                TELEGRAF_SUBMIT_FAIL.load(Ordering::Relaxed),
            ),
            None
        ));

        // Send data points (approximately) every minute
        Timer::after_secs(60).await;
    }
}
