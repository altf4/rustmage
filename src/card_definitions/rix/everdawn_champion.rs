pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventCombatDamageToSelf,
        )],
    }],
    extras: &CardExtras {
        replacement_effects: &[ReplacementSpec::PreventCombatDamageToSelf],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
