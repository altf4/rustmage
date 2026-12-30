pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::discard_hand(PlayerSet::Controller)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::draw(2)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::IncreaseControlledColorDamageThisTurn {
                color: ChoiceColor::Red,
                amount: 2,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
