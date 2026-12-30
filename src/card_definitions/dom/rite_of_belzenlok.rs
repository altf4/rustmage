pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12118),
                2,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12118),
                2,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(12121),
                1,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
