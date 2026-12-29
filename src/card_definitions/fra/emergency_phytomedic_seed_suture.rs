// Typed Oracle behavior; see paired provenance.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Green])],
        enters_prepared: true,
        prepared_spell: Some(Card(5442)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
