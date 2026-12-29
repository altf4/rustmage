pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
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
                text: "Create a 1/1 white Spirit creature token with flying.",
                targets: TargetPlan::NONE,
                program: &[Instruction::create_tokens(Card(5342), 1)],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
