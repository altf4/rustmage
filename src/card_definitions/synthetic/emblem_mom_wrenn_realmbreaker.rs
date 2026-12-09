pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Emblem,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::EmblemPlayPermanentFromGraveyard],
    }],
    deck_limit: None,
    ..CardRules::EMPTY
};
