pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Sacrificed {
                filter: SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                },
                own_turn: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayExileDepartedSource { skip: 1 },
                Instruction::ExileDepartedSourceReflexive { ability: 2 },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::GraveCreatureSourcePower { maximum: None }),
            program: &[Instruction::ReturnTargets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
