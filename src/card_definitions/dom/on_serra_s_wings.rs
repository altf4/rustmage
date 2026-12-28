pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedLegendary,
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentKeywords(
                Keywords::FLYING
                    .union(Keywords::VIGILANCE)
                    .union(Keywords::LIFELINK),
            ),
        ],
    }],
    ..CardRules::EMPTY
};
