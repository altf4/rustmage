const PRESENT: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ARTIFACT_KIND)),
    minimum: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    entry: EntryTapped::Always,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::KeywordGrant(
            KeywordGrant::source(Keywords::MENACE).when(PRESENT),
        )],
    }],
    ..CardRules::EMPTY
};
