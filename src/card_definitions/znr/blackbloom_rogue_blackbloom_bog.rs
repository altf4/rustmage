const OPPONENT_GRAVEYARD: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0));
const THRESHOLD_BONUS: ScalingModifier = ScalingModifier::source(
    StatValue::AtLeast {
        value: &OPPONENT_GRAVEYARD,
        minimum: 8,
    },
    3,
    0,
);

const THRESHOLD_ABILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Modify,
    fragments: &[StaticAbilityFragment::ScalingModifier(THRESHOLD_BONUS)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    static_groups: THRESHOLD_ABILITY,
    ..CardRules::EMPTY
};
