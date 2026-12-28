// Typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 0,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(16),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(16),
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
                loyalty: Some(-3),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::LoseLifeScaled(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter {
                    zone: CountZone::Battlefield,
                    relation: 0,
                    kind: 16,
                    exclude: 0,
                    subtype: None,
                    basic: false,
                    other: false,
                    cards_only: false,
                })),
            )],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                loyalty: Some(-8),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Player {
                opponent_only: true,
            }),
            program: &[Instruction::GainControlOfTargetPlayersPermanents { kinds: 1 | 16 }],
            cycling: false,
            exhaust: false,
            once_per_turn: false,
            sorcery: true,
        },
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
