pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on target creature.",
                targets: one(TargetRule::Creature),
                program: &[Instruction::PutCounters {
                    subject: Subject::Targets,
                    kind: CounterKind::PlusOne,
                    amount: 1,
                }],
            },
            SpellMode {
                text: "Proliferate.",
                targets: TargetPlan::NONE,
                program: &[Instruction::Proliferate(AmountValue::Fixed(1))],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
