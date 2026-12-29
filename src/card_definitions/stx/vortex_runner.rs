const EIGHT_LANDS: StatValue = StatValue::AtLeast {
    value: &StatValue::CONTROLLER_LANDS,
    minimum: 8,
};
const POWER: ScalingModifier = ScalingModifier {
    subject: Subject::Source,
    value: EIGHT_LANDS,
    stats: Stats {
        power: 1,
        toughness: 0,
    },
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Modify,
    fragments: &[
        StaticAbilityFragment::StaticRuleGrant(
            KeywordGrant::source(Keywords::CANT_BE_BLOCKED).when(EIGHT_LANDS),
        ),
        StaticAbilityFragment::ScalingModifier(POWER),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
