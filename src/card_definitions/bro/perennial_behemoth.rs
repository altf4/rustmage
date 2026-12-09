pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    activated: &[ActivatedAbility::unearth(ManaCost {
        generic: 0,
        colored: [0, 0, 0, 0, 2, 0],
    })],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLandFromGraveyard],
    }],
    ..CardRules::EMPTY
};
