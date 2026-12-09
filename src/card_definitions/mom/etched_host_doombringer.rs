pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Drain an opponent",
                targets: one(TargetRule::Player {
                    opponent_only: true,
                }),
                program: &[
                    Instruction::LoseLife(PlayerSet::Targeted, 2),
                    Instruction::GainLife(PlayerSet::Controller, 2),
                ],
            },
            SpellMode {
                text: "Change a battle’s defense",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::Any,
                    predicate: &TargetPredicate::Kinds(256),
                }),
                program: &[
                    Instruction::IfLiveTarget {
                        predicate: LiveTargetPredicate::BattleProtectedByOpponent,
                        skip: 2,
                    },
                    Instruction::RemoveCountersOfKind {
                        subject: Subject::Targets,
                        kind: CounterKind::Defense,
                        amount: 3,
                    },
                    Instruction::Skip(1),
                    Instruction::PutCounters {
                        subject: Subject::Targets,
                        kind: CounterKind::Defense,
                        amount: 3,
                    },
                ],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
