pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::TRANSFORMING
    },
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::ward::<1>()],
    ..CardRules::EMPTY
};
