pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_sacrifice(
                    SacrificeFilter {
                        source_only: true,
                        ..SacrificeFilter::ANY
                    },
                    1,
                ),
                Instruction::Proliferate(AmountValue::Fixed(1)),
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::Any),
            program: &[Instruction::Damage(AmountValue::DeathEventPower)],
        },
    ],
    ..CardRules::EMPTY
};
