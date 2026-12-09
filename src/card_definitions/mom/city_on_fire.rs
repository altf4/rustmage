// Directly authored from the pinned Oracle and XMage implementation.
const TRIPLE: ReplacementSpec = ReplacementSpec::MultiplyControlledDamage(3);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, TRIPLE)],
    }],
    extras: &CardExtras {
        has_convoke: true,
        replacement_effects: &[TRIPLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
