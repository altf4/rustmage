pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[
            Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
            Instruction::gain_life(2),
        ],
    )],
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(1),
                &[
                    Instruction::lose_life(1),
                    Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                        LibraryLook::Fixed(3),
                        LibrarySelectionSpec {
                            count: LibrarySelectionCount::Fixed(1),
                            filter: LibrarySelectionFilter::Any,
                            optional: false,
                            reveal: false,
                            remainder: LibraryRemainder::Graveyard,
                        },
                    )),
                ],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-3),
                &[Instruction::SacrificeGreatestPower],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-8),
                &[
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                    Instruction::MayDiscardOrLoseLife {
                        players: PlayerSet::Opponent,
                        amount: 3,
                    },
                ],
            )
        },
    ],
    ..CardRules::EMPTY
};
