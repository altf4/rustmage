const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};
const CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::Kinds(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[
                Instruction::ExileTopLibrary {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(3),
                    result: LibraryExile::Remember,
                },
                Instruction::GrantExiledCreatureCastWhileControlPlaneswalker("Lukka"),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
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
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[Instruction::PermanentsDealPowerDamageToPlayers {
                filters: &[BattlefieldFilter::YOUR_CREATURE],
                players: PlayerSet::Opponent,
            }],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
