pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::StaticRuleGrant(
                KeywordGrant::source(Keywords::MAX_ONE_BLOCKER),
            )],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::CounterRule(CounterGrant::plus_one(
                Keywords::MAX_ONE_BLOCKER,
            ))],
        },
    ],
    ..CardRules::EMPTY
};
