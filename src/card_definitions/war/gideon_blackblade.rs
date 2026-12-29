const LOYALTY: ActivatedAbility = ActivatedAbility {
    sorcery: true,
    ..ActivatedAbility::untargeted(ActivationCost::ZERO, &[])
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
                StaticAbilityFragment::BaseStatSetter(BASE),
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
            cost: ActivationCost::loyalty(1),
            targets: TargetPlan::up_to(1, TargetRule::OTHER_CREATURE_YOU_CONTROL),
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
            cost: ActivationCost::loyalty(-6),
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::EXILE],
            ..LOYALTY
        },
    ],
    ..CardRules::EMPTY
};
