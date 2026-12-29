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
        TriggeredAbility::on_departure(
            DepartureRule::SELF_DIES_AS_CREATURE,
            &[Instruction::ReturnSourceAsEnchantment],
        ),
    ],
    ..CardRules::EMPTY
};
