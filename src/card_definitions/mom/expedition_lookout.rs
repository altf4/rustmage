const GRAVEYARD_SIZE: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0));
const THRESHOLD: StatValue = StatValue::AtLeast {
    value: &GRAVEYARD_SIZE,
    minimum: 8,
};
const LOOKOUT_ABILITIES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Rule,
    fragments: &[
        StaticAbilityFragment::AttackWithoutDefenderWhen(StepGuard::Expression {
            value: GRAVEYARD_SIZE,
            minimum: Some(8),
            maximum: None,
        }),
        StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(THRESHOLD),
        ),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::DEFENDER,
    static_groups: LOOKOUT_ABILITIES,
    ..CardRules::EMPTY
};
