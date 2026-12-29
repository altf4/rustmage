pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::create_tokens(Card(5269), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::TRAMPLE,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::TRAMPLE,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::grant_group(
                BattlefieldGroup::YOUR_CREATURES,
                Keywords::TRAMPLE,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
