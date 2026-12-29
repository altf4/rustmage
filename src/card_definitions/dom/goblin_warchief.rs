const REDUCTION: SpellReduction = SpellReduction {
    source_only: false,
    filter: CastFilter::Subtype("Goblin"),
    amount: SpellReductionAmount::Fixed(1),
    turn: CostTurn::Any,
    guard: StepGuard::Always,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(REDUCTION)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter {
                    subtype: Some("Goblin"),
                    ..CreatureFilter::YOURS
                },
                Keywords::HASTE,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
