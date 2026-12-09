// https://docs.rs/bevy_trenchbroom/latest/src/bevy_trenchbroom/config/mod.rs.html#29
const QUAKE_UNITS_PER_BEVY_UNIT: f32 = 39.37008;
const QUAKE_TICKS_PER_SECOND: f32 = 20.0;
const BEVY_UNITS_PER_METER: f32 = 1.0;

#[derive(Clone, Copy)]
pub enum LengthUnits {
    Quake,
    Bevy,
    Meters,
}

#[derive(Clone, Copy)]
pub enum DurationUnits {
    QuakeTicks,
    Seconds,
}

#[derive(Clone, Copy)]
pub struct Length(pub f32, pub LengthUnits);

impl Length {
    pub fn to(&self, units: LengthUnits) -> Length {
        let n = self.0;

        match (self.1, units) {
            (LengthUnits::Bevy, LengthUnits::Quake) => Length(n * QUAKE_UNITS_PER_BEVY_UNIT, units),
            (LengthUnits::Quake, LengthUnits::Bevy) => Length(n / QUAKE_UNITS_PER_BEVY_UNIT, units),
            (LengthUnits::Bevy, LengthUnits::Meters) => Length(n * BEVY_UNITS_PER_METER, units),
            (LengthUnits::Meters, LengthUnits::Bevy) => Length(n / BEVY_UNITS_PER_METER, units),
            (LengthUnits::Quake, LengthUnits::Meters) => self.to(LengthUnits::Bevy).to(units),
            (LengthUnits::Meters, LengthUnits::Quake) => self.to(LengthUnits::Bevy).to(units),
            _ => *self,
        }
    }
}

#[derive(Clone, Copy)]
pub struct Duration(pub f32, pub DurationUnits);

impl Duration {
    pub fn to(&self, units: DurationUnits) -> Duration {
        let n = self.0;

        match (self.1, units) {
            (DurationUnits::QuakeTicks, DurationUnits::Seconds) => {
                Duration(n / QUAKE_TICKS_PER_SECOND, units)
            }
            (DurationUnits::Seconds, DurationUnits::QuakeTicks) => {
                Duration(n * QUAKE_TICKS_PER_SECOND, units)
            }
            _ => *self,
        }
    }
}
