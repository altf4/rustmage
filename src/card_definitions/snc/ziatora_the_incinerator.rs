pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_END_STEP,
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
            targets: one(TargetRule::Any),
            program: &[
                Instruction::damage_amount(AmountValue::SacrificeCostPower),
                Instruction::create_tokens(Card::from_catalogue_id(5302), 3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
