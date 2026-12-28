// Directly authored from the pinned Oracle and XMage implementation.
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Rule,
    fragments: &[StaticAbilityFragment::AttackWithoutDefenderWhen(
        StepGuard::SourcePowerAtLeast(5),
    )],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::DEFENDER,
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
