pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(3, &[ChoiceColor::Green; 2]),
                ManaCost::with_symbols(3, &[ChoiceColor::Blue, ChoiceColor::Green]),
                ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2]),
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::create_tokens(Card::from_catalogue_id(5271), 1)],
    )],
    ..CardRules::EMPTY
};
