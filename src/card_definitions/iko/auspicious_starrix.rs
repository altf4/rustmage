pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(5, &[ChoiceColor::Green])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::SourceMutations,
                nonland: false,
            },
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    )],
    ..CardRules::EMPTY
};
