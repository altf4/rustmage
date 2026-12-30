const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
        StepGuard::at_least(StatValue::ArtifactEnteredThisTurn, 1),
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::DEFENDER,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
