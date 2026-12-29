// Exact-source Saga control followed by frozen EOT boosts and an optional fight.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: TargetPlan::up_to(
                2,
                TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::TotalManaValueAtMost(6),
                },
            ),
            program: &[Instruction::GainControlTargetsUntilSourceLeaves],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                BattlefieldGroup::YOUR_CREATURES,
                BattlefieldGroupEffect::Modify {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                    keywords: Keywords::VIGILANCE,
                },
            )],
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::up_to(
                    1,
                    TargetRule::Grouped {
                        base: &TargetRule::CREATURE,
                        constraint: TargetGroupConstraint::OtherThanGroup(0),
                    },
                ),
            ]),
            program: &[Instruction::Fight {
                source: 0,
                recipient: 1,
            }],
        },
    ],
    ..CardRules::EMPTY
};
