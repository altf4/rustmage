const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::ActivatedPermanentKindsProhibited(
        CREATURE_KIND | ARTIFACT_KIND | PLANESWALKER_KIND,
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
