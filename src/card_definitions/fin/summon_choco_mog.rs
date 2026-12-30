pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                1,
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                1,
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                1,
                0,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 4 },
            &[Instruction::grow_group(
                BattlefieldGroup::YOUR_OTHER_CREATURES,
                1,
                0,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
