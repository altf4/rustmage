pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    keywords: Keywords::MUTATE.union(Keywords::LIFELINK),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(2, &[ChoiceColor::White; 2])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::create_tokens(Card::from_catalogue_id(5252), 2)],
    )],
    ..CardRules::EMPTY
};
