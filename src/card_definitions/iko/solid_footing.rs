pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
        },
        StaticAbilityGroup {
            line: 3,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttachmentCombatToughnessWithKeyword(
                Keywords::VIGILANCE,
            )],
        },
    ],
    ..CardRules::EMPTY
};
