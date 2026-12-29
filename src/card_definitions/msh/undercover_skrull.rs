// Whole printed behavior from the complete frozen Oracle and pinned Java sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::SourceGraveyardAllTypes {
            kind: 1,
            minimum: 2,
        },
        StaticAbilityFragment::SourceGraveyardBonus {
            kind: 1,
            minimum: 2,
            stats: Stats {
                power: 2,
                toughness: 2,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
