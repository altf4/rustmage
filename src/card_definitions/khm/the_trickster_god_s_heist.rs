pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Creature,
                min: 2,
                max: 2,
            }),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::ExchangeControlTargets,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Filtered {
                            base: &object(0),
                            predicate: &TargetPredicate::WithoutKinds(1),
                        },
                        predicate: &TargetPredicate::Nonbasic,
                    },
                    constraint: TargetGroupConstraint::SharedCardType,
                },
                min: 2,
                max: 2,
            }),
            program: &[
                Instruction::May { skip: 1 },
                Instruction::ExchangeControlTargets,
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::Player {
                opponent_only: false,
            }),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, 3),
                Instruction::GainLife(PlayerSet::Controller, 3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
