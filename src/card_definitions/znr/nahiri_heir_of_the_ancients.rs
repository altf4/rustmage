const EQUIPMENT: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Equipment"),
    basic: false,
    other: false,
    cards_only: false,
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
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 6,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::AnyOf(&[
                        LibrarySelectionFilter::Subtype("Warrior"),
                        LibrarySelectionFilter::Subtype("Equipment"),
                    ]),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(6),
                destination: LibraryPickDestination::Hand,
                public: false,
                maximum_mana_value: None,
            })],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(object(1 | 64)),
            program: &[Instruction::DamageScaled(AmountValue::Sum(&[
                EQUIPMENT, EQUIPMENT,
            ]))],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
