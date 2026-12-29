// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(2),
                TargetPlan::Groups(&[
                    TargetSpec::up_to(2, TargetRule::CREATURE),
                    TargetSpec::up_to(2, TargetRule::LAND),
                ]),
                &[Instruction::UntapAllTargets],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::battlefield(
                ActivationCost::loyalty(-3),
                one(TargetRule::CREATURE),
                &[Instruction::grow(Subject::Targets, 5, 5)],
            )
        },
        ActivatedAbility {
            sorcery: true,
            ..ActivatedAbility::untargeted(
                ActivationCost::loyalty(-10),
                &[Instruction::SelectLibrary(LibrarySelectionEffect {
                    spec: LibrarySelectionSpec {
                        count: LibrarySelectionCount::All,
                        filter: LibrarySelectionFilter::Kinds(CREATURE_KIND | LAND_KIND),
                        optional: true,
                        reveal: false,
                        remainder: LibraryRemainder::BottomRandom,
                    },
                    look: LibraryLook::Fixed(10),
                    destination: LibraryPickDestination::Battlefield,
                    public: false,
                    maximum_mana_value: None,
                })],
            )
        },
    ],
    ..CardRules::EMPTY
};
