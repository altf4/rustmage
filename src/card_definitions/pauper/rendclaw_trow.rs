pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::WITHER,
    triggers: &[TriggeredAbility::PERSIST],
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(2, &[ChoiceColor::Green])],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
