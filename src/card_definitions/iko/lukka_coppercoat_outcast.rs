const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: true,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
const CREATURE: LibrarySelectionFilter = LibrarySelectionFilter::Kinds(1);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::ExileTopLibraryRemember {
                    players: PlayerSet::Controller,
                    amount: AmountValue::Fixed(3),
                },
                Instruction::GrantExiledCreatureCastWhileControlPlaneswalker("Lukka"),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::creature_you_control()),
            program: &[
                Instruction::RememberCount(AmountValue::TargetPermanentManaValue(0)),
                Instruction::Exile,
                Instruction::SelectLibraryTo(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        look: 0,
                        count: LibrarySelectionCount::Fixed(1),
                        filter: CREATURE,
                        optional: false,
                        reveal: true,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::UntilMatchAboveManaValue {
                        filter: CREATURE,
                        bound: AmountValue::RememberedCount,
                    },
                    destination: LibraryPickDestination::Battlefield,
                    public: true,
                    maximum_mana_value: None,
                }),
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::PermanentsDealPowerDamageToPlayers {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: 0,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: PlayerSet::Opponent,
            }],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
