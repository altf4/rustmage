const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LandMana {
            recipients: LandManaRecipients::YouControl,
            production: ManaProduction::any_color(1),
        }],
    }],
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
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 2,
                    relation: 0,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            }),
            program: &[Instruction::AnimateTargetsUntilNextTurn {
                creature_types: AnimationCreatureTypes::Additional(&["Elemental"]),
                base: (3, 3),
                keywords: Keywords::VIGILANCE
                    .union(Keywords::HEXPROOF)
                    .union(Keywords::HASTE),
            }],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-2),
                ..ActivationCost::ZERO
            },
            program: &[
                Instruction::Mill(PlayerSet::Controller, MillAmount::Fixed(3)),
                Instruction::SelectMilled(MilledSelectionSpec {
                    filter: MilledFilter::Permanent,
                    count: MilledCount::Range {
                        minimum: 0,
                        maximum: 1,
                    },
                    destination: MilledDestination::Hand,
                }),
            ],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-7),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::CreateEmblem(Card::from_catalogue_id(6080))],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};
