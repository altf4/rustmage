const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost::loyalty(1),
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(CREATURE_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(1),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-2),
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                }),
            ]),
            program: &[Instruction::power_damage(&[0], 1)],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost::loyalty(-7),
            program: &[
                Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(
                    crate::engine::SelfGrantedAbilityKind::CombatDamageAsUnblocked,
                ),
            ],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
