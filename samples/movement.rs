use std::fmt;

// A watch movement that borrows its hands from a shared dial.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Complication {
    Date,
    Gmt { offset: i8 },
}

pub struct Movement<'a> {
    pub caliber: &'a str,
    pub beats_per_hour: u32,
    complications: Vec<Complication>,
}

impl<'a> Movement<'a> {
    pub const RESERVE_HOURS: u16 = 70;

    pub fn new(caliber: &'a str) -> Self {
        Self { caliber, beats_per_hour: 28_800, complications: vec![Complication::Date] }
    }

    pub fn with_gmt(mut self, offset: i8) -> Self {
        self.complications.push(Complication::Gmt { offset });
        self
    }
}

impl fmt::Display for Movement<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} @ {} bph, {}h reserve", self.caliber, self.beats_per_hour, Self::RESERVE_HOURS)
    }
}
