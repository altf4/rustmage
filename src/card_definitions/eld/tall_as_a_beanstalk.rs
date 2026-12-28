pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Giant"),
            StaticAbilityFragment::AttachmentKeywords(Keywords::REACH),
            StaticAbilityFragment::attachment_stats(3, 3),
        ],
    }],
    extras: &CardExtras {
        attached_subtype: Some("Giant"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
