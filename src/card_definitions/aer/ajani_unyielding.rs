// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(2),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 3,
                    count: LibrarySelectionCount::All,
                    filter: LibrarySelectionFilter::NonlandPermanent,
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomAny,
                },
                look: LibraryLook::Fixed(3),
                destination: LibraryPickDestination::Hand,
                public: true,
                maximum_mana_value: None,
            })],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::ExileAndGainLifeEqualPower],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-9),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::PutControlledPermanentCounterBatchWithOthers {
                all: &[(
                    ControlledPermanentFilter {
                        all_kinds: 1,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::PlusOne,
                    5,
                )],
                other: &[(
                    ControlledPermanentFilter {
                        all_kinds: 64,
                        ..ControlledPermanentFilter::ANY
                    },
                    CounterKind::Loyalty,
                    5,
                )],
            }],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 4,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
