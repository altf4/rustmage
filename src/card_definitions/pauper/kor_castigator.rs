pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ForbiddenBlocker(&[
            TargetPredicate::Subtype("Eldrazi"),
            TargetPredicate::Subtype("Scion"),
        ])],
    }],
    ..CardRules::EMPTY
};
