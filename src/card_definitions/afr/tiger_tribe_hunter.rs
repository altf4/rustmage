pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfAttacksWithTotalPowerAtLeast(6),
            &[
                Instruction::may_sacrifice_remembering(
                    SacrificeFilter::OTHER_CREATURE,
                    SacrificeValue::Power { double_for: None },
                    1,
                ),
                Instruction::Reflexive { ability: 1 },
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage_amount(AmountValue::SacrificeCostPower)],
        },
    ],

    ..CardRules::EMPTY
};
