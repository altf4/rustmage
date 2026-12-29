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
            program: &[Instruction::SelectLibrary(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(ARTIFACT_KIND),
                    optional: false,
                    reveal: true,
                    remainder: LibraryRemainder::BottomRandom,
                },
                look: LibraryLook::UntilKinds(ARTIFACT_KIND),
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
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Stat(StatValue::Count(CountFilter::controlled(ARTIFACT_KIND))),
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
            targets: one(TargetRule::OPPONENT),
            program: &[Instruction::GainControlOfTargetPlayersPermanents {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
            }],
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
