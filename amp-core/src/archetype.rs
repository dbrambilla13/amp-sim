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
    /// Reference: Marshall JCM800 2203. The Plexi's preamp plus a cold-clipper stage, master
    /// volume, EL34s: tighter and more compressed.
    BritishLead,
    /// Reference: Trainwreck Express (country rock to classic rock). The tone stack right after
    /// the first triode, so Treble also sets how hard the next two stages are driven; EL34s
    /// with a master.
    BoutiqueCrunch,
    /// Reference: Peavey 5150, lead channel. Four cascaded 12AX7 stages (the second a cold
    /// clipper), a cathode follower into the tone stack, post gain, four 6L6s.
    ModernHighGain,
}

impl Archetype {
    pub const ALL: [Archetype; 6] = [
        Archetype::BritishChime,
        Archetype::AmericanClean,
        Archetype::BritishCrunch,
        Archetype::BritishLead,
        Archetype::BoutiqueCrunch,
        Archetype::ModernHighGain,
    ];

    /// Name shown to the musician.
    pub fn display_name(self) -> &'static str {
        match self {
            Archetype::BritishChime => "British Chime",
            Archetype::AmericanClean => "American Clean",
            Archetype::BritishCrunch => "British Crunch",
            Archetype::BritishLead => "British Lead",
            Archetype::BoutiqueCrunch => "Boutique Crunch",
            Archetype::ModernHighGain => "Modern High Gain",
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
