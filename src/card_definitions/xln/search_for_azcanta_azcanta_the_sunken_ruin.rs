pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::surveil(1),
            Instruction::If {
                guard: StepGuard::at_least(StatValue::GRAVEYARD_CARDS, 7),
                skip: 2,
            },
            Instruction::may_if(OptionalCondition::TransformableSource, 1),
            Instruction::TransformSource,
        ],
    }],
    ..CardRules::EMPTY
};
