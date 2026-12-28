const AFFINITY: SpellReduction = SpellReduction {
    source_only: true,
    filter: CastFilter::Any,
    turn: CostTurn::Any,
    guard: StepGuard::Always,
    amount: SpellReductionAmount::Stat {
        value: StatValue::Count(CountFilter {
            zone: CountZone::Battlefield,
            relation: 0,
            kind: 2,
            exclude: 0,
            subtype: Some("Mountain"),
            basic: false,
            other: false,
            cards_only: false,
        }),
        factor: 1,
    },
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CostReduction(0, AFFINITY)],
    }],
    extras: &CardExtras {
        cost_reductions: &[AFFINITY],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
