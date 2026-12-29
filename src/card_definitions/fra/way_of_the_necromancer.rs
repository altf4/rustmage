// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(2)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureDies {
                relation: CastRelation::You,
                other: false,
                nontoken: false,
                subtype: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[BattlefieldFilter {
                    kinds: 64,
                    ..BattlefieldFilter::YOURS
                }],
                BattlefieldGroupEffect::AddCounters {
                    kind: CounterKind::Loyalty,
                    amount: AmountValue::Fixed(1),
                },
            )],
        },
    ],
    ..CardRules::EMPTY
};
