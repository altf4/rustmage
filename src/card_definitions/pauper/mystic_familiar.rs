const BONUSES: &[ScalingModifier] = &[ScalingModifier {
    subject: Subject::Source,
    value: StatValue::AtLeast {
        value: &StatValue::GraveyardCards,
        minimum: 7,
    },
    stats: Stats {
        power: 1,
        toughness: 1,
    },
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::FLYING,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::ScalingModifier(BONUSES[0]),
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::PROTECTION_BLACK).when(StatValue::AtLeast {
                    value: &StatValue::GraveyardCards,
                    minimum: 7,
                }),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
