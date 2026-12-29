// Draft typed behavior; remains gated pending complete rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        prepared_spell: Some(Card(5440)),
        enters_prepared: true,
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
