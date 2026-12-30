pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 8),
    keywords: Keywords::TRAMPLE,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CostReduction(SpellReduction {
                source_only: true,
                filter: CastFilter::Any,
                amount: SpellReductionAmount::CreaturePower {
                    filter: CreatureFilter::YOURS,
                    greatest: true,
                },
                turn: CostTurn::Any,
                guard: StepGuard::Always,
            })],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                CreatureFilter::OTHER_YOURS,
                Keywords::TRAMPLE,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
