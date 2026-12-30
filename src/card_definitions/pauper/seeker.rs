pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AttachedForbiddenBlocker(&[
            TargetPredicate::WithoutColors(colors::WHITE),
            TargetPredicate::WithoutKinds(ARTIFACT_KIND),
        ])],
    }],

    ..CardRules::EMPTY
};
