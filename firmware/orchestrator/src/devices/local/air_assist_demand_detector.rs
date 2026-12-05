use crate::{
    AirAssistDemandDetectResources, input_change_detector::InputChangeDetector,
    telemetry::queue_telemetry_data_point,
};
use embassy_rp::gpio::{Input, Level, Pull};
use embassy_time::Duration;
use hoshiguma_api::AirAssistDemand;
use hoshiguma_common::telemetry::{emit_prometheus_state_set, format_prometheus_line};

crate::variable_watch!(air_assist_demand, AirAssistDemand, 1);

#[embassy_executor::task]
pub(crate) async fn task(r: AirAssistDemandDetectResources) {
    #[cfg(feature = "trace")]
    crate::trace::name_task("air assist demand detect").await;

    let pin = Input::new(r.detect, Pull::Down);
    let mut input =
        InputChangeDetector::new(pin, Duration::from_millis(100), Duration::from_millis(100));

    let tx = AIR_ASSIST_DEMAND.sender();

    loop {
        let state = input.wait_for_change().await;

        let state = match state {
            Level::Low => AirAssistDemand::Idle,
            Level::High => AirAssistDemand::Demand,
        };

        let now = crate::wall_time::now();
        emit_prometheus_state_set(state, |variant, active| {
            queue_telemetry_data_point(format_prometheus_line(
                format_args!("air_assist_demand{{state=\"{variant}\"}} {active}"),
                now,
            ));
        });

        tx.send(state);
    }
}
