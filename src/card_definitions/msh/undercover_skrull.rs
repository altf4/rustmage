// Whole printed behavior from the complete frozen Oracle and pinned Java sources.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Type,
    fragments: &[
        StaticAbilityFragment::SourceGraveyardAllTypes {
            kind: CREATURE_KIND,
            minimum: 2,
        },
        StaticAbilityFragment::ScalingModifier(ScalingModifier::source(
            StatValue::AtLeast {
                value: &StatValue::Count(CountFilter::in_your_graveyard(CREATURE_KIND)),
                minimum: 2,
            },
            2,
            2,
        )),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::TAP_ANY_COLOR],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
