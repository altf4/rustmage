pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfAmountAtLeast {
                value: AmountValue::Stat(StatValue::SourceUntapped),
                minimum: 1,
                skip: 3,
            },
            Instruction::May { skip: 2 },
            Instruction::TapSource,
            Instruction::Proliferate(AmountValue::Fixed(1)),
        ],
    }],
    ..CardRules::EMPTY
};
