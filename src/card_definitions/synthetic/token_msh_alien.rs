// The exact Alien has haste and attacks each combat if able.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttacksEachCombat],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    keywords: Keywords::HASTE,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
