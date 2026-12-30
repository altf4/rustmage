pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::may_sacrifice(
                SacrificeFilter {
                    kinds: CREATURE_KIND | ARTIFACT_KIND,
                    ..SacrificeFilter::OTHER_CREATURE
                },
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::up_to(2, TargetRule::CREATURE),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
