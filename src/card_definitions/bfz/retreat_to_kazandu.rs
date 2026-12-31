pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::modal(&[
            SpellMode {
                text: "Put a +1/+1 counter on target creature",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::put_counters(
                    Subject::Targets,
                    CounterKind::PlusOne,
                    1,
                )],
            },
            SpellMode {
                text: "Gain 2 life",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(2)],
            },
        ])],
    )],
    ..CardRules::EMPTY
};
