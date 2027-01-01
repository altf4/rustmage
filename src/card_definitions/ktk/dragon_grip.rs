pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    extras: &CardExtras {
        self_cast_timing: Some(SelfCastTiming::ControlCreaturePowerAtLeast(4)),
        ..CardExtras::EMPTY
    },
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::FIRST_STRIKE),
        ],
    }],
    ..CardRules::EMPTY
};
