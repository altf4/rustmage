pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::VIGILANCE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(
            0,
            ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn,
        )],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Guardian Naga // Banishing Coils"),
        adventure_spell: Some(Card(16546)),
        replacement_effects: &[ReplacementSpec::PreventAllDamageToSelfDuringOwnTurn],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
