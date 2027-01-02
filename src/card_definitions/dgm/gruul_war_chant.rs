const ATTACKERS: CreatureFilter = CreatureFilter {
    attacking: true,
    ..CreatureFilter::YOURS
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                ATTACKERS,
                Keywords::MENACE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[ATTACKERS],
                stats: Stats {
                    power: 1,
                    toughness: 0,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
