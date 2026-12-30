pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            2,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Each,
                    amount: AmountValue::Fixed(1),
                    result: LibraryExile::Remember,
                },
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::ARTIFACT_OR_CREATURE),
            &[
                Instruction::ExileTargetsRemember,
                Instruction::GrantRememberedExilesToEntryEmblem,
            ],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::ExileGraveyardRememberCards(PlayerSet::Each),
                Instruction::GrantRememberedExilesToEntryEmblem,
                Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 3)),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        linked_exile_emblem_as_enters: Some(Card::from_catalogue_id(9306)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
