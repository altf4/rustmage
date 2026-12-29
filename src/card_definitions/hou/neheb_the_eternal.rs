pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 6),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(3),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_SECOND_MAIN,
            &[Instruction::AddManaScaled {
                color: ChoiceColor::Red,
                amount: AmountValue::OpponentLifeLostThisTurn,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
