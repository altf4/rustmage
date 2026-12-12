pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::NONE,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 0, 1, 0],
                tap: true,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::ReturnToHand,
                    filter: SacrificeFilter {
                        kinds: 0,
                        subtype: None,
                        keywords: Keywords::NONE,
                        other: false,
                        source_only: true,
                        nonland: false,
                        tokens: None,
                        artifact_enchantment_or_token: false,
                    },
                }),
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::NONE,
            program: &[Instruction::SelectLibraryTo(LibrarySelectionEffect {
                spec: LibrarySelectionSpec {
                    look: 4,
                    count: LibrarySelectionCount::Fixed(1),
                    filter: LibrarySelectionFilter::Kinds(2),
                    optional: true,
                    reveal: true,
                    remainder: LibraryRemainder::Graveyard,
                },
                look: LibraryLook::Fixed(4),
                destination: LibraryPickDestination::BattlefieldTapped,
                public: true,
                maximum_mana_value: None,
            })],
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 0,
                colored: [0, 0, 0, 0, 2, 0],
                discard: true,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            origin: ActivationOrigin::Hand,
            guard: ActivationGuard::Always,
            sorcery: false,
            once_per_turn: false,
            cycling: false,
            exhaust: false,
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Filtered {
                    base: &TargetRule::Object {
                        zone: TargetZone::Graveyard,
                        kinds: 0,
                        relation: 0,
                        other: false,
                        nonland: false,
                        tapped: false,
                        min_mana: 0,
                        max_mana: u32::MAX,
                    },
                    predicate: &TargetPredicate::Nonlegendary,
                },
                min: 0,
                max: usize::MAX,
            }),
            program: &[
                Instruction::ActivationXWithMinimum {
                    symbols: 2,
                    minimum: 0,
                },
                Instruction::TargetsExactlyX,
                Instruction::ReturnAllTargetsToHand,
            ],
        },
    ],
    ..CardRules::EMPTY
};
