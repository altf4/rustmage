pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::PROTECTION_GREEN,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PermanentCounterKindProhibition {
            kinds: 1,
            kind: CounterKind::PlusOne,
            relation: CastRelation::Opponent,
        }],
    }],
    ..CardRules::EMPTY
};
