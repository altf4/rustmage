pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::loyalty(
            1,
            TargetPlan::Groups(&[
                TargetSpec::up_to(1, TargetRule::CREATURE),
                TargetSpec::up_to(1, TargetRule::LAND),
            ]),
            &[Instruction::UntapAllTargets],
        ),
        ActivatedAbility::loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::SelectLibraryToHandRememberCount(
                LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::DistinctCardTypes(CREATURE_KIND | LAND_KIND),
                        filter: LibrarySelectionFilter::Any,
                        optional: true,
                        reveal: true,
                        remainder: LibraryRemainder::Graveyard,
                    },
                    look: LibraryLook::Fixed(4),
                    destination: LibraryPickDestination::Hand,
                    public: true,
                    maximum_mana_value: None,
                },
            )],
        ),
        ActivatedAbility::loyalty(
            -8,
            TargetPlan::NONE,
            &[
                Instruction::CreateEmblem(Card(18697)),
                Instruction::create_tokens(Card(18395), 3),
            ],
        ),
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
