const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0)),
    minimum: 8,
};
const BONUS: ScalingModifier = ScalingModifier::source(THRESHOLD, 1, 0);
const THRESHOLD_ABILITY: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::KeywordGrant(KeywordGrant::source(Keywords::MENACE).when(THRESHOLD)),
        StaticAbilityFragment::ScalingModifier(BONUS),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: THRESHOLD_ABILITY,
    ..CardRules::EMPTY
};
