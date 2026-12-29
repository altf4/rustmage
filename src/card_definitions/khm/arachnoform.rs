pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedAllCreatureTypes,
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
            StaticAbilityFragment::attachment_stats(2, 2),
        ],
    }],
    ..CardRules::EMPTY
};
