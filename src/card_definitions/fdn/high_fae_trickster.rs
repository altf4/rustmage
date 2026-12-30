// Direct typed behavior from the complete paired Oracle and pinned XMage sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::CastTiming(CastFilter::Any)],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
