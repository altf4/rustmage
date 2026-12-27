const REPLACEMENT: ReplacementSpec = ReplacementSpec::ReplaceCreatureTokens(Card(5569));
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, REPLACEMENT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[REPLACEMENT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
