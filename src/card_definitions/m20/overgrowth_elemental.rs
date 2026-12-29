pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Filtered {
                base: &TargetRule::Object(ObjectTarget {
                    other: true,
                    ..ObjectTarget::YOURS
                }),
                predicate: &TargetPredicate::Subtype("Elemental"),
            }),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::PlusOne,
                1,
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(
                DepartureRule::YOUR_OTHER_CREATURE_DIES,
            ),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::gain_life(1),
                Instruction::IfEventObjectSubtype {
                    subtype: "Elemental",
                    skip: 1,
                },
                Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
            ],
        },
    ],
    ..CardRules::EMPTY
};
