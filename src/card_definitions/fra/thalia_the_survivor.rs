// Draft typed implementation; admission awaits complete spell-cost integration and tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::LIFELINK,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};

const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::OpponentNoncreatureSpellTax(1)],
}];
