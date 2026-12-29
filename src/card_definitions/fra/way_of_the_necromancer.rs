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
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule::YOUR_CREATURE_DIES),
            targets: TargetPlan::NONE,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    kinds: 64,
                    ..BattlefieldFilter::YOURS
                }]),
                CounterKind::Loyalty,
                1,
            )],
        },
    ],
    ..CardRules::EMPTY
};
