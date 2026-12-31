use rustmage_core::cards::authored::{CardExtras, CardRules, one};
use rustmage_core::cards::*;

pub(super) const BESTOW_COST: ManaCost = ManaCost {
    colored: [0, 0, 0, 0, 2, 0],
    generic: 0,
};

// Independent spell and permanent fixtures, so the engine can be checked
// before any bestow card is linked into the catalogue.
pub(super) const CREATURE: CardRules = CardRules {
    effect: Effect::Creature(0, 1),
    extras: &CardExtras {
        bestow: Some((Card::from_catalogue_id(7560), BESTOW_COST)),
        x_symbols: 1,
        x_entry_counters: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
pub(super) const AURA: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        bestow_parent: Some(Card::from_catalogue_id(9996)),
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
