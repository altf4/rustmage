// Direct Oracle and pinned XMage behavior; gated pending interaction validation.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::Replacement(
        0,
        ReplacementSpec::NoncombatDamageToOpponentPlus(1),
    )],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::PROWESS],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
