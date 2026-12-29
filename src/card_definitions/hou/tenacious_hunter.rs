// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::VIGILANCE.union(Keywords::DEATHTOUCH))
                .when(StatValue::AnyCreatureHasCounter(CounterKind::MinusOne)),
        )],
    }],
    ..CardRules::EMPTY
};
