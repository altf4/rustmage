pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 7),
    activated: &[ActivatedAbility::unearth(ManaCost::with_symbols(
        0,
        &[ChoiceColor::Green; 2],
    ))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::PlayLandFromGraveyard],
    }],
    ..CardRules::EMPTY
};
