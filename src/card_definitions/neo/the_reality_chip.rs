pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    activated: &ActivatedAbility::reconfigure(ManaCost {
        generic: 2,
        colored: [0, 1, 0, 0, 0, 0],
    }),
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
