pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    extras: &CardExtras {
        transforming_double_face: true,
        disturb_cost: Some(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        ..CardExtras::EMPTY
    },
    keywords: Keywords::FIRST_STRIKE,
    triggers: &[TriggeredAbility::ward::<1>()],
    ..CardRules::EMPTY
};
