pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::mill(PlayerSet::Controller, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::MilledCardKinds {
                    any: INSTANT_OR_SORCERY,
                    excluded: 0,
                },
                minimum: 1,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    )],
    extras: &CardExtras::TRANSFORMING,
    ..CardRules::EMPTY
};
