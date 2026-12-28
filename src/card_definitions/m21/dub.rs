pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Knight"),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FIRST_STRIKE),
            StaticAbilityFragment::attachment_stats(2, 2),
        ],
    }],
    extras: &CardExtras {
        attached_subtype: Some("Knight"),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
