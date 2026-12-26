const LOYALTY: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    exhaust: false,
    cycling: false,
    once_per_turn: false,
};

const BASE: BaseStatSetter = BaseStatSetter {
    power: Some(4),
    toughness: Some(4),
    own_turn: true,
    condition: None,
};
const PREVENTION: ReplacementSpec = ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        starting_loyalty: 4,
        base_stat_setter: Some(BASE),
        replacement_effects: &[PREVENTION],
        ..CardExtras::EMPTY
    },
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Type,
            fragments: &[
                StaticAbilityFragment::SourceCounterCreature {
                    own_turn: true,
                    kind: CounterKind::Loyalty,
                    minimum: 0,
                    form: SourceCreatureForm::AddCreature,
                    subtypes: &["Human", "Soldier"],
                    keywords: Keywords::INDESTRUCTIBLE,
                },
                StaticAbilityFragment::BaseStatSetter(0, BASE),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::Replacement(0, PREVENTION)],
        },
    ],
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(1),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec {
                rule: TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 0,
                    other: true,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                min: 0,
                max: 1,
            }),
            program: &[Instruction::ChooseGrantKeywords {
                subject: Subject::Targets,
                choices: &[
                    Keywords::VIGILANCE,
                    Keywords::LIFELINK,
                    Keywords::INDESTRUCTIBLE,
                ],
            }],
            ..LOYALTY
        },
        ActivatedAbility {
            cost: ActivationCost {
                loyalty: Some(-6),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Object {
                zone: TargetZone::Battlefield,
                kinds: 0,
                relation: -1,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::Exile],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
