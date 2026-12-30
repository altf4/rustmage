pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MUTATE
        .union(Keywords::FLYING)
        .union(Keywords::TRAMPLE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Red],
                ),
                ManaCost::with_symbols(
                    3,
                    &[ChoiceColor::Blue, ChoiceColor::Blue, ChoiceColor::Green],
                ),
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfMutates,
        &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::Fixed(1),
                nonland: true,
            },
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::NonlandPermanent,
                skip: 4,
            },
            Instruction::may(2),
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    )],
    ..CardRules::EMPTY
};
