const COPY_FIRST: ReplacementSpec = ReplacementSpec::FirstTokensCopyAttached;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(1 | 16))),
    aura: Some(AuraSpec {
        kinds: 17,
        relation: CastRelation::You,
    }),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, COPY_FIRST)],
    }],
    ..CardRules::EMPTY
};
