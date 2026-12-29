pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::LifeEventAmount,
            )],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                ..DepartureRule::CREATURE_DIES
            }),
            &[Instruction::ReturnSourceAsEnchantment],
        ),
    ],
    ..CardRules::EMPTY
};
