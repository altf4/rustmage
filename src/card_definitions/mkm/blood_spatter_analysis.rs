pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::OPPOSING_CREATURE),
            program: &[Instruction::damage(3)],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDiesBatch {
                filter: CreatureFilter::ANY,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(1)),
                Instruction::put_counters(Subject::Source, CounterKind::Bloodstain, 1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::Stat(StatValue::SourceCounters(CounterKind::Bloodstain)),
                    minimum: 5,
                    skip: 2,
                },
                Instruction::SacrificeSourceOrSkip { skip: 1 },
                Instruction::Reflexive { ability: 2 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::in_your_graveyard(1)),
            program: &[Instruction::RETURN_TO_HAND],
        },
    ],
    ..CardRules::EMPTY
};
