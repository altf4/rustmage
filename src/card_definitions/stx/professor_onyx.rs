pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        &[Instruction::lose_and_gain_life(2)],
    )],
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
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
        ),
        ActivatedAbility::loyalty(
            -3,
            TargetPlan::NONE,
            &[Instruction::SacrificeGreatestPower(PlayerSet::Opponent)],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[Instruction::MayDiscardOrLoseLife {
                players: PlayerSet::Opponent,
                amount: 3,
            }; 7],
        ),
    ],
    ..CardRules::EMPTY
};
