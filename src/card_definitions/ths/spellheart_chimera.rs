pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 3),
    keywords: Keywords::FLYING.union(Keywords::TRAMPLE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Cda,
        fragments: &[StaticAbilityFragment::DynamicStats(DynamicStats {
            power: Some(StatExpr {
                value: StatValue::Count(CountFilter::in_your_graveyard(INSTANT_OR_SORCERY)),
                multiplier: 1,
                offset: 0,
            }),
            toughness: None,
        })],
    }],
    ..CardRules::EMPTY
};
