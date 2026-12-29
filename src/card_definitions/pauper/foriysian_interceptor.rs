pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    keywords: Keywords::FLASH.union(Keywords::DEFENDER),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::BlockAdditionalAttackers(Some(1))],
    }],
    ..CardRules::EMPTY
};
