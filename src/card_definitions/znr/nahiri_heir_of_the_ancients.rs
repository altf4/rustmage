const EQUIPMENT: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    subtype: Some("Equipment"),
    ..CountFilter::controlled(0)
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::NONE,
            &[
                Instruction::CreateTokensScaledRememberEntrants {
                    token: Card(9597),
                    amount: AmountValue::Fixed(1),
                    tapped: false,
                },
                Instruction::MayAttachOneEquipmentToRememberedEntrant,
            ],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::SelectLibrary(LibrarySelectionEffect::to_hand(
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
        ),
        ActivatedAbility::loyalty(
            -3,
            one(TargetRule::CREATURE_OR_PLANESWALKER),
            &[Instruction::damage_amount(AmountValue::Sum(&[
                EQUIPMENT, EQUIPMENT,
            ]))],
        ),
    ],
    ..CardRules::EMPTY
};
