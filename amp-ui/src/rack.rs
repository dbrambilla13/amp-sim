//! The rack: a row of slots, each empty or holding one module. The order of the slots is the
//! order of the signal.

/// Slots in the rack today. The encoding ([`Rack::to_bits`]) has room for [`MAX_SLOTS`].
pub const SLOTS: usize = 5;
/// The most slots [`Rack::to_bits`] can store: four bits each in a `u64`.
pub const MAX_SLOTS: usize = 16;
const BITS_PER_SLOT: u32 = 4;

/// What a slot can hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ModuleKind {
    /// The overdrive pedal.
    Overdrive,
    /// The amplifier; its model is chosen on its face.
    Amp,
    /// The cabinet: a convolver for a recorded IR.
    Cab,
}

/// Where a module sits relative to the amp. The DSP runs pedals at the guitar's level, in front
/// of the preamp, and the cabinet on the amp's output, so the rack keeps that order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Stage {
    BeforeAmp,
    Amp,
    AfterAmp,
}

impl ModuleKind {
    pub const ALL: [ModuleKind; 3] = [ModuleKind::Overdrive, ModuleKind::Amp, ModuleKind::Cab];

    /// Name shown to the musician.
    pub fn display_name(self) -> &'static str {
        match self {
            ModuleKind::Overdrive => "Overdrive",
            ModuleKind::Amp => "Amp",
            ModuleKind::Cab => "Cabinet IR",
        }
    }

    /// The short family name shown on the slot's bar.
    pub fn family(self) -> &'static str {
        match self {
            ModuleKind::Overdrive => "Pedal",
            ModuleKind::Amp => "Amp",
            ModuleKind::Cab => "Cab",
        }
    }

    pub fn stage(self) -> Stage {
        match self {
            ModuleKind::Overdrive => Stage::BeforeAmp,
            ModuleKind::Amp => Stage::Amp,
            ModuleKind::Cab => Stage::AfterAmp,
        }
    }

    /// The amp cannot leave the rack: the DSP has no path from a pedal to the cabinet without it.
    pub fn removable(self) -> bool {
        self != ModuleKind::Amp
    }

    /// Stored code. Never reuse or renumber one: racks are saved in hosts' projects.
    fn code(self) -> u64 {
        match self {
            ModuleKind::Overdrive => 1,
            ModuleKind::Amp => 2,
            ModuleKind::Cab => 3,
        }
    }

    fn from_code(code: u64) -> Option<Self> {
        Self::ALL.into_iter().find(|k| k.code() == code)
    }
}

/// The rack. Always valid: at most one module of each kind, the amp present, pedals before it and
/// the cabinet after it. Every change that would break that is refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rack {
    slots: [Option<ModuleKind>; SLOTS],
}

impl Default for Rack {
    /// Pedal, amp and cabinet in the first three slots.
    fn default() -> Self {
        let mut slots = [None; SLOTS];
        slots[0] = Some(ModuleKind::Overdrive);
        slots[1] = Some(ModuleKind::Amp);
        slots[2] = Some(ModuleKind::Cab);
        Self { slots }
    }
}

impl Rack {
    pub fn slots(&self) -> &[Option<ModuleKind>; SLOTS] {
        &self.slots
    }

    pub fn get(&self, slot: usize) -> Option<ModuleKind> {
        self.slots.get(slot).copied().flatten()
    }

    pub fn position(&self, kind: ModuleKind) -> Option<usize> {
        self.slots.iter().position(|s| *s == Some(kind))
    }

    pub fn contains(&self, kind: ModuleKind) -> bool {
        self.position(kind).is_some()
    }

    /// Whether `slots` keeps the rack's rules.
    fn valid(slots: &[Option<ModuleKind>; SLOTS]) -> bool {
        let mut last = Stage::BeforeAmp;
        let mut seen = [false; ModuleKind::ALL.len()];
        for kind in slots.iter().flatten() {
            let i = ModuleKind::ALL
                .iter()
                .position(|k| k == kind)
                .unwrap_or_default();
            if seen[i] || kind.stage() < last {
                return false;
            }
            seen[i] = true;
            last = kind.stage();
        }
        slots.contains(&Some(ModuleKind::Amp))
    }

    fn apply(&mut self, slots: [Option<ModuleKind>; SLOTS]) -> bool {
        let ok = Self::valid(&slots);
        if ok {
            self.slots = slots;
        }
        ok
    }

    /// Whether `kind` can go into the empty `slot`.
    pub fn can_place(&self, kind: ModuleKind, slot: usize) -> bool {
        let mut slots = self.slots;
        match slots.get_mut(slot) {
            Some(s @ None) => *s = Some(kind),
            _ => return false,
        }
        Self::valid(&slots)
    }

    /// Put `kind` into the empty `slot`. Returns whether it did.
    pub fn place(&mut self, kind: ModuleKind, slot: usize) -> bool {
        self.can_place(kind, slot) && {
            self.slots[slot] = Some(kind);
            true
        }
    }

    /// Empty `slot`. Returns whether it did (the amp stays).
    pub fn remove(&mut self, slot: usize) -> bool {
        let mut slots = self.slots;
        match slots.get_mut(slot) {
            Some(s @ Some(_)) => *s = None,
            _ => return false,
        }
        self.apply(slots)
    }

    /// Whether the module in `slot` can swap places with its neighbour `step` slots away
    /// (-1 left, 1 right), empty or not.
    pub fn can_move(&self, slot: usize, step: isize) -> bool {
        self.moved(slot, step).is_some()
    }

    fn moved(&self, slot: usize, step: isize) -> Option<[Option<ModuleKind>; SLOTS]> {
        let to = slot.checked_add_signed(step).filter(|&t| t < SLOTS)?;
        self.slots.get(slot)?.as_ref()?;
        let mut slots = self.slots;
        slots.swap(slot, to);
        Self::valid(&slots).then_some(slots)
    }

    /// Swap the module in `slot` with its neighbour `step` slots away. Returns whether it did.
    pub fn move_by(&mut self, slot: usize, step: isize) -> bool {
        match self.moved(slot, step) {
            Some(slots) => {
                self.slots = slots;
                true
            }
            None => false,
        }
    }

    /// The rack as a number, for the host's project. Slot `i` is four bits at `4 * i`; 0 is empty.
    pub fn to_bits(&self) -> u64 {
        self.slots.iter().enumerate().fold(0, |bits, (i, s)| {
            bits | s.map_or(0, ModuleKind::code) << (BITS_PER_SLOT * i as u32)
        })
    }

    /// The rack stored by [`Rack::to_bits`]. Unknown modules (from a newer version) become
    /// empty slots; a rack that breaks the rules becomes the default.
    pub fn from_bits(bits: u64) -> Self {
        let mut slots = [None; SLOTS];
        for (i, slot) in slots.iter_mut().enumerate() {
            *slot = ModuleKind::from_code((bits >> (BITS_PER_SLOT * i as u32)) & 0xf);
        }
        if Self::valid(&slots) {
            Self { slots }
        } else {
            Self::default()
        }
    }
}

const _: () = assert!(SLOTS <= MAX_SLOTS);

#[cfg(test)]
mod tests {
    use super::*;
    use ModuleKind::*;

    #[test]
    fn default_is_pedal_amp_cab() {
        let rack = Rack::default();
        assert_eq!(rack.get(0), Some(Overdrive));
        assert_eq!(rack.get(1), Some(Amp));
        assert_eq!(rack.get(2), Some(Cab));
        assert_eq!(rack.get(3), None);
    }

    #[test]
    fn bits_round_trip() {
        let mut rack = Rack::default();
        assert!(rack.move_by(2, 1));
        assert!(rack.move_by(3, 1));
        assert_eq!(rack.get(4), Some(Cab));
        assert_eq!(Rack::from_bits(rack.to_bits()), rack);
    }

    #[test]
    fn bad_bits_give_the_default() {
        // Two amps.
        assert_eq!(Rack::from_bits(0x22), Rack::default());
        // No amp.
        assert_eq!(Rack::from_bits(0x1), Rack::default());
        // Cabinet before the amp.
        assert_eq!(Rack::from_bits(0x23), Rack::default());
    }

    #[test]
    fn unknown_modules_become_empty() {
        let rack = Rack::from_bits(0xf21);
        assert_eq!(rack.get(0), Some(Overdrive));
        assert_eq!(rack.get(1), Some(Amp));
        assert_eq!(rack.get(2), None);
    }

    #[test]
    fn one_of_each_kind() {
        let mut rack = Rack::default();
        assert!(!rack.place(Overdrive, 3));
        assert!(!rack.place(Cab, 3));
        assert!(rack.remove(2));
        assert!(rack.place(Cab, 4));
    }

    #[test]
    fn order_is_kept() {
        let mut rack = Rack::default();
        // The pedal cannot pass the amp, nor the amp the cabinet.
        assert!(!rack.move_by(0, 1));
        assert!(!rack.move_by(1, 1));
        assert!(!rack.move_by(0, -1));
        assert!(rack.remove(2));
        assert!(rack.move_by(1, 1));
        assert!(!rack.can_place(Cab, 0));
        assert!(rack.can_place(Cab, 4));
        assert!(!rack.place(Overdrive, 3));
    }

    #[test]
    fn amp_stays() {
        let mut rack = Rack::default();
        assert!(!rack.remove(1));
        assert!(!rack.remove(4));
        assert!(rack.contains(Amp));
    }
}
