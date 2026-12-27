pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HEXPROOF,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForbiddenBlocker(&[
            TargetPredicate::WithoutKeyword(Keywords::FLYING),
        ])],
    }],
    ..CardRules::EMPTY
};
