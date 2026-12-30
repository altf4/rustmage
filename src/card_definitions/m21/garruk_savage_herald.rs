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
            &[Instruction::SelectLibrary(LibrarySelectionEffect {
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
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::Grouped {
                    base: &TargetRule::CREATURE,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                }),
            ]),
            &[Instruction::power_damage(&[0], 1)],
        ),
        ActivatedAbility::loyalty(
            -7,
            TargetPlan::NONE,
            &[
                Instruction::GrantControlledCreatureSelfAbilityUntilEndOfTurn(
                    crate::engine::SelfGrantedAbilityKind::CombatDamageAsUnblocked,
                ),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
