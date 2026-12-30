pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 1 },
            &[Instruction::search(SearchSpec::reveal_to_hand(
                SearchFilter::AllOf(&[SearchFilter::BasicLand, SearchFilter::Subtype("Plains")]),
                1,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 2 },
            &[Instruction::create_tokens(Card(10353), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Chapter { number: 3 },
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
