pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::PROTECTION_GREEN,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PermanentCounterKindProhibition {
            kinds: CREATURE_KIND,
            kind: CounterKind::PlusOne,
            relation: CastRelation::Opponent,
        }],
    }],
    ..CardRules::EMPTY
};
