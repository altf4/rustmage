// Oracle and pinned XMage evidence are recorded in the paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        mayhem_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Red])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
