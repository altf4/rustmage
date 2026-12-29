pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::HASTE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Oil,
                2,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::YOUR_END_STEP,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPaySourceCounters {
                    kind: CounterKind::Oil,
                    amount: 2,
                    skip: 1,
                },
                Instruction::Skip(1),
                Instruction::ReturnSourceToHand(TargetZone::Battlefield),
            ],
        },
    ],
    ..CardRules::EMPTY
};
