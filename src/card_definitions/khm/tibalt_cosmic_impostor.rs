pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(2),
                &[
                    Instruction::ExileTopLibrary {
                        players: PlayerSet::Each,
                        amount: AmountValue::Fixed(1),
                        result: LibraryExile::Remember,
                    },
                    Instruction::GrantRememberedExilesToEntryEmblem,
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::ARTIFACT_OR_CREATURE),
                &[
                    Instruction::ExileTargetsRemember,
                    Instruction::GrantRememberedExilesToEntryEmblem,
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[
                    Instruction::ExileGraveyardRememberCards(PlayerSet::Each),
                    Instruction::GrantRememberedExilesToEntryEmblem,
                    Instruction::AddMana(ManaProduction::colored(ChoiceColor::Red, 3)),
                ],
            )
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        linked_exile_emblem_as_enters: Some(Card::from_catalogue_id(9306)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
