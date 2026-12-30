pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &ActivatedAbility::reconfigure(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::LookAtLibraryTop],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PlayFromLibraryTopWhileAttachedToCreature],
        },
    ],
    ..CardRules::EMPTY
};
