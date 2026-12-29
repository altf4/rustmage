pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    deck_limit: None,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::PutControlledPermanentCounterBatch(&[(
            ControlledPermanentFilter {
                subtype: Some("Garruk"),
                ..ControlledPermanentFilter::ANY
            },
            CounterKind::Loyalty,
            1,
        )]),
    ])],
    ..CardRules::EMPTY
};
