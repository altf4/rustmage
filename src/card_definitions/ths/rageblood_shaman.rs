const OTHER_MINOTAURS: CreatureFilter = CreatureFilter {
    required_kinds: CREATURE_KIND,
    ..CreatureFilter::OTHER_YOURS.with_subtype("Minotaur")
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::TRAMPLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(KeywordGrant::matching(
                OTHER_MINOTAURS,
                Keywords::TRAMPLE,
            )),
            StaticAbilityFragment::CreatureGroupBonus {
                filters: &[OTHER_MINOTAURS],
                stats: Stats {
                    power: 1,
                    toughness: 1,
                },
            },
        ],
    }],
    ..CardRules::EMPTY
};
