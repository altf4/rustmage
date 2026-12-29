// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::EnsureJaceToken,
                Instruction::EmpowerJace(AmountValue::Fixed(5)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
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
