pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility::attacks(&[
            Instruction::may_sacrifice_remembering(
                SacrificeFilter::OTHER_CREATURE,
                SacrificeValue::Power {
                    double_for: Some("Giant"),
                },
                1,
            ),
            Instruction::Reflexive { ability: 1 },
        ]),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::Any),
            program: &[Instruction::damage_amount(AmountValue::SacrificeCostPower)],
        },
    ],
    ..CardRules::EMPTY
};
