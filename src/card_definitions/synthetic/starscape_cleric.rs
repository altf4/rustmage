pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5257), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::LifeGained {
                first_only: false,
                own_turn: false,
            },
            &[Instruction::LoseLife(
                PlayerSet::Opponent,
                AmountValue::Fixed(1),
            )],
        ),
    ],
    keywords: Keywords::FLYING.union(Keywords::CANT_BLOCK),
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Black])),
        offspring_copy: Some(Card(5257)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
