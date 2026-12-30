const RIOT: KeywordGrant = KeywordGrant::matching(
    CreatureFilter {
        tokens: Some(false),
        ..CreatureFilter::YOURS
    },
    Keywords::RIOT,
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledSpellsUncounterable(1)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::KeywordGrant(RIOT)],
        },
    ],
    ..CardRules::EMPTY
};
