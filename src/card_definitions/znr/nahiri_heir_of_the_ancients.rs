const EQUIPMENT: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Equipment"),
    ..CountFilter::controlled(0)
}));
const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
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
            cost: ActivationCost::loyalty(-2),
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
            cost: ActivationCost::loyalty(-3),
            targets: one(TargetRule::CREATURE_OR_PLANESWALKER),
            program: &[Instruction::damage_amount(AmountValue::Sum(&[
                EQUIPMENT, EQUIPMENT,
            ]))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
