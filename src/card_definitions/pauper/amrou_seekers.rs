pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForbiddenBlocker(&[
            TargetPredicate::WithoutColors(colors::WHITE),
            TargetPredicate::WithoutKinds(ARTIFACT_KIND),
        ])],
    }],
    ..CardRules::EMPTY
};
