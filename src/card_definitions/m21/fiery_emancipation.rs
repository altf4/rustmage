const TRIPLE: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(3);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TRIPLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[TRIPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
