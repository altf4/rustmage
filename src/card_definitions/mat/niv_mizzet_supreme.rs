pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING.union(Keywords::HEXPROOF_MONOCOLORED),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::GrantGraveyardJumpStartForColorCount(
            2,
        )],
    }],
    ..CardRules::EMPTY
};
