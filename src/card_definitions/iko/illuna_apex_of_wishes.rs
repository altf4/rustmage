pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::MUTATE
        .union(Keywords::FLYING)
        .union(Keywords::TRAMPLE),
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[
                ManaCost {
                    generic: 3,
                    colored: [0, 2, 0, 1, 0, 0],
                },
                ManaCost {
                    generic: 3,
                    colored: [0, 2, 0, 0, 1, 0],
                },
            ],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfMutates,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ExileUntilPermanents {
                amount: AmountValue::Fixed(1),
                nonland: true,
            },
            Instruction::IfRememberedExileMatches {
                filter: LibrarySelectionFilter::NonlandPermanent,
                skip: 4,
            },
            Instruction::May { skip: 2 },
            Instruction::ReturnExiledResultToHands,
            Instruction::Skip(1),
            Instruction::PutRememberedExiledPermanentsOntoBattlefield,
        ],
    }],
    ..CardRules::EMPTY
};
