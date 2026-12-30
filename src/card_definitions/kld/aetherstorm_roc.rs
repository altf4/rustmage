pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::enters_you(EntryPredicate::kinds(CREATURE_KIND)),
            &[Instruction::PutPlayerCountersScaled {
                players: PlayerSet::Controller,
                kind: PlayerCounterKind::Energy,
                amount: AmountValue::Fixed(1),
            }],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::up_to(1, TargetRule::DEFENDING_CREATURE),
            program: &[
                Instruction::MayPayPlayerCounters {
                    cost: PlayerCounterCost {
                        kind: PlayerCounterKind::Energy,
                        amount: 2,
                    },
                    skip: 2,
                },
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
                Instruction::Tap(Subject::Targets),
            ],
        },
    ],
    ..CardRules::EMPTY
};
