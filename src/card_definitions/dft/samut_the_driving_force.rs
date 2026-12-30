const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Noncreature,
    amount: SpellReductionAmount::Stat {
        value: StatValue::ControllerSpeed,
        factor: 1,
    },
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
const GROUPS: &[StaticAbilityGroup] = &[
    StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::StartYourEngines],
    },
    StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::CreatureGroupScaling {
            filters: &[CreatureFilter::OTHER_YOURS],
            value: StatValue::ControllerSpeed,
            stats: Stats {
                power: 1,
                toughness: 0,
            },
        }],
    },
    StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::FIRST_STRIKE
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
