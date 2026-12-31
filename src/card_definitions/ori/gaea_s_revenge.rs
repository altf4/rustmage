pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(8, 5),
    keywords: Keywords::HASTE,
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Rule,
        fragments: &[
            StaticAbilityFragment::CannotBeTargetedBySourcesWithoutColor(ChoiceColor::Green),
        ],
    }],
    extras: &CardExtras {
        uncounterable: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
