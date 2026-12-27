pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(7, 6),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CannotBeBlockedByCreaturesWithPowerAtMost(3)],
    }],
    extras: &CardExtras {
        adventure_identity: Some("Dread Linnorm // Scale Deflection"),
        adventure_spell: Some(Card(16534)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
