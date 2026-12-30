// Oracle and official Star Trek release notes reviewed.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::PlayPermanentFromGraveyardOrOutsideOnceEachTurn],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
