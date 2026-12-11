/// The amplifier styles the model reproduces.
///
/// The user-facing names are descriptive; the reference circuits are noted on each variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Archetype {
    /// Reference: Vox AC30 Top Boost. EL84s without global feedback, top-boost tone stack.
    BritishChime,
    /// Reference: Fender Twin Reverb (blackface). 6L6s with feedback, Fender FMV tone stack.
    #[default]
    AmericanClean,
    /// Reference: Marshall Plexi (1959 Super Lead). Cascaded triodes, EL34s, Marshall FMV stack.
    BritishCrunch,
}

impl Archetype {
    pub const ALL: [Archetype; 3] = [
        Archetype::BritishChime,
        Archetype::AmericanClean,
        Archetype::BritishCrunch,
    ];

    /// Name shown to the musician.
    pub fn display_name(self) -> &'static str {
        match self {
            Archetype::BritishChime => "British Chime",
            Archetype::AmericanClean => "American Clean",
            Archetype::BritishCrunch => "British Crunch",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_unique() {
        for (i, a) in Archetype::ALL.iter().enumerate() {
            for b in &Archetype::ALL[i + 1..] {
                assert_ne!(a.display_name(), b.display_name());
            }
        }
    }
}
