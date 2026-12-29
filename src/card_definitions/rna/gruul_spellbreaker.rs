pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::RIOT.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::HEXPROOF).during_your_turn(),
            ),
            StaticAbilityFragment::PlayerHexproofOnYourTurn,
        ],
    }],
    ..CardRules::EMPTY
};
