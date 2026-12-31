const ENCHANTED: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::controlled(ENCHANTMENT_KIND)),
    minimum: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::LIFELINK).when(ENCHANTED),
            ),
            StaticAbilityFragment::ScalingModifier(ScalingModifier::source(ENCHANTED, 1, 1)),
        ],
    }],
    ..CardRules::EMPTY
};
