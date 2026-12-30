const TWO_DRAWS: StatValue = StatValue::AtLeast {
    value: &StatValue::CardsDrawnThisTurn,
    minimum: 2,
};
const TOUGHNESS: ScalingModifier = ScalingModifier::source(TWO_DRAWS, 0, 2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::REACH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::KeywordGrant(
                KeywordGrant::source(Keywords::VIGILANCE).when(TWO_DRAWS),
            ),
            StaticAbilityFragment::ScalingModifier(TOUGHNESS),
        ],
    }],
    ..CardRules::EMPTY
};
