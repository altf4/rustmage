const NONTOKEN: CreatureFilter = CreatureFilter {
    tokens: Some(false),
    ..CreatureFilter::YOURS
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                NONTOKEN,
                Keywords::VIGILANCE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[NONTOKEN],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
