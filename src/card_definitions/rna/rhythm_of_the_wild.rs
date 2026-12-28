const RIOT: KeywordGrant = KeywordGrant {
    condition: None,
    requires_life_gain: false,
    filter: CreatureFilter {
        tokens: Some(false),
        ..CreatureFilter::YOURS
    },
    source_only: false,
    own_turn: false,
    keywords: Keywords::RIOT,
};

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
            fragments: &[StaticAbilityFragment::KeywordGrant(0, RIOT)],
        },
    ],
    ..CardRules::EMPTY
};
