pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_ARTIFACT_ENTERS,
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::PlusOne,
                1,
            )],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::Tap(Subject::Targets)],
        },
    ],
    ..CardRules::EMPTY
};
