const CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::Kinds(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(3),
                    result: LibraryExile::Remember,
                },
                Instruction::GrantExiledCreatureCastWhileControlPlaneswalker("Lukka"),
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
                Instruction::EXILE,
                Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::Fixed(1),
                        filter: CREATURE,
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::UntilMatchAboveManaValue {
                        filter: CREATURE,
                        bound: AmountValue::MovedCount,
                    },
                    destination: LibraryPickDestination::Battlefield,
                    public: true,
                    maximum_mana_value: None,
                }),
            ],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[Instruction::PermanentsDealPowerDamageToPlayers {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                players: PlayerSet::Opponent,
            }],
        ),
    ],
    ..CardRules::EMPTY
};
