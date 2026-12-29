pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on this creature.",
                targets: TargetPlan::NONE,
                program: &[Instruction::put_counters(
                    Subject::Source,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Return target creature to its owner's hand.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::RETURN_TO_HAND],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
