pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::YOUR_FIRST_MAIN,
            &[Instruction::AddManaSplitScaled {
                first: ChoiceColor::Red,
                second: ChoiceColor::Green,
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Raccoon"),
                    ..CountFilter::controlled(0)
                })),
            }],
        ),
        TriggeredAbility::untargeted(TriggerCondition::Expend(4), &[Instruction::gain_life(3)]),
        TriggeredAbility::untargeted(
            TriggerCondition::Expend(8),
            &[Instruction::exile_and_play_through_next_turn(2)],
        ),
    ],
    ..CardRules::EMPTY
};
