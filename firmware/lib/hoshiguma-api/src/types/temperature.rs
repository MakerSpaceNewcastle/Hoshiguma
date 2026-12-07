use crate::{OnewireAddress, OnewireTemperatureSensorReading};
use defmt::Format;
use serde::{Deserialize, Serialize};
use strum::{EnumCount, EnumIter};

pub type TemperatureReading = Result<f32, ()>;

#[derive(
    Debug, Format, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, EnumIter, EnumCount,
)]
pub enum TemperatureSensor {
    OrchastratorPcb,

    CoolerPcb,
    CoolantReservoir,

    UnknownOnewire(OnewireAddress),
}

impl core::fmt::Display for TemperatureSensor {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::OrchastratorPcb => f.write_str("orchastrator_pcb"),
            Self::CoolerPcb => f.write_str("cooler_pcb"),
            Self::CoolantReservoir => f.write_str("coolant_reservoir"),
            Self::UnknownOnewire(addr) => write!(f, "unknown_onewire_{addr:x}"),
        }
    }
}

#[derive(Debug, Format, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct TemperatureSensorReading {
    pub sensor: TemperatureSensor,
    pub reading: TemperatureReading,
}

impl From<OnewireTemperatureSensorReading> for TemperatureSensorReading {
    fn from(value: OnewireTemperatureSensorReading) -> Self {
        Self {
            sensor: TemperatureSensor::UnknownOnewire(value.address),
            reading: value.reading,
        }
    }
}
