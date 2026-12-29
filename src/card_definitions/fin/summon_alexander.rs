const PREVENT: &[Instruction] = &[Instruction::PreventControlledCreatureDamageThisTurn];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLYING,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 1 }, PREVENT),
        TriggeredAbility::untargeted(TriggerCondition::Chapter { number: 2 }, PREVENT),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::affect_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                BattlefieldGroupEffect::Tap,
            )],
        ),
    ],
    ..CardRules::EMPTY
};
