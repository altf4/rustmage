pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::exactly(2, TargetRule::CREATURE),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::exactly(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::Filtered {
                        base: &TargetRule::Filtered {
                            base: &TargetRule::PERMANENT,
                            predicate: &TargetPredicate::WithoutKinds(CREATURE_KIND),
                        },
                        predicate: &TargetPredicate::Nonbasic,
                    },
                    constraint: TargetGroupConstraint::SharedCardType,
                },
            ),
            program: &[Instruction::may(1), Instruction::ExchangeControlTargets],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: one(TargetRule::PLAYER),
            program: &[
                Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(3)),
                Instruction::gain_life(3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
