const EQUIPMENT: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Equipment"),
    ..CountFilter::controlled(0)
}));
const LOYALTY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card(9597),
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::MayAttachOneEquipmentToRememberedEntrant,
            ],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
                LibraryLook::Fixed(6),
                LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AnyOf(&[
                        LibrarySelectionFilter::Subtype("Warrior"),
                        LibrarySelectionFilter::Subtype("Equipment"),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
            ))],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::Damage(AmountValue::Sum(&[
                EQUIPMENT, EQUIPMENT,
            ]))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
