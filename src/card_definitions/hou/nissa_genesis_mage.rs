// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Groups(&[
                TargetSpec {
                    rule: TargetRule::Creature,
                    min: 0,
                    max: 2,
                },
                TargetSpec {
                    rule: TargetRule::Object {
                        zone: TargetZone::Battlefield,
                        kinds: 2,
                        relation: -1,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    min: 0,
                    max: 2,
                },
            ]),
            program: &[Instruction::UntapAllTargets],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: 5,
                toughness: 5,
            }],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-10),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 10,
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::Kinds(1 | 2),
                    optional: true,
                    reveal: false,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::Fixed(10),
                destination: LibraryPickDestination::Battlefield,
                public: false,
                maximum_mana_value: None,
            })],
            cycling: false,
            exhaust: false,
            sorcery: true,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
