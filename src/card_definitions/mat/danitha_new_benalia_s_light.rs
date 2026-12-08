pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::VIGILANCE
        .union(Keywords::TRAMPLE)
        .union(Keywords::LIFELINK),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastAuraOrEquipmentFromGraveyardOnceEachOwnTurn],
    }],
    ..CardRules::EMPTY
};
