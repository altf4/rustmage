const INCREASE: ReplacementSpec = ReplacementSpec::ControlledColorOrKindDamageToOpponentPlus {
    colors: colors::RED,
    kinds: ARTIFACT_KIND,
    amount: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, INCREASE)],
    }],
    ..CardRules::EMPTY
};
