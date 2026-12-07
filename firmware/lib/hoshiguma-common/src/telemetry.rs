use chrono::{DateTime, Utc};
use core::fmt::{Arguments, Write};
use heapless::String;
use strum::IntoEnumIterator;

pub type FormatPrometheusResult<const LEN: usize> = Result<String<LEN>, core::fmt::Error>;

pub fn format_prometheus_line<const LEN: usize>(
    args: Arguments,
    timestamp: Option<DateTime<Utc>>,
) -> FormatPrometheusResult<LEN> {
    let mut line_str = String::new();

    line_str.write_fmt(args)?;

    if let Some(timestamp) = timestamp {
        let timestamp_ms = timestamp.timestamp_millis();

        line_str.write_fmt(format_args!(" {timestamp_ms}"))?;
    }

    Ok(line_str)
}

pub fn emit_prometheus_state_set<E, F>(active: E, mut emit: F)
where
    E: IntoEnumIterator + PartialEq,
    F: FnMut(E, u8),
{
    for variant in E::iter() {
        let value = u8::from(variant == active);
        emit(variant, value);
    }
}
