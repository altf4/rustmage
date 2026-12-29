pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE.union(Keywords::FLYING),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(3, &[ChoiceColor::Red])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::create_tokens(Card(10088), 1)],
    )],
    ..CardRules::EMPTY
};
