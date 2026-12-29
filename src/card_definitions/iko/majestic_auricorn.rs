pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::MUTATE.union(Keywords::VIGILANCE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(3, &[ChoiceColor::White])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[Instruction::gain_life(4)],
    )],
    ..CardRules::EMPTY
};
