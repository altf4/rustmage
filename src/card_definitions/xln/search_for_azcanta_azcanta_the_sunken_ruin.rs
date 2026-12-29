pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras::TRANSFORMING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_UPKEEP,
        &[
            Instruction::surveil(1),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::TransformableSource, 1),
            Instruction::TransformSource,
        ],
    )],
    ..CardRules::EMPTY
};
