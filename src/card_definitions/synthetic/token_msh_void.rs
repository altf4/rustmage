// The exact legendary Void recipe has a mandatory attack requirement.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttacksEachCombat],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    deck_limit: None,
    keywords: Keywords::FLYING.union(Keywords::INDESTRUCTIBLE),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
