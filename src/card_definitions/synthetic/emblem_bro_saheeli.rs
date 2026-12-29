const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Artifact,
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    deck_limit: None,
    effect: Effect::Emblem,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CreatureGroupBonus {
                filters: &[CreatureFilter {
                    required_kinds: ARTIFACT_KIND,
                    ..CreatureFilter::YOURS
                }],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            }],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
        },
    ],
    ..CardRules::EMPTY
};
