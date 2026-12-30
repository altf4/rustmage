pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    deck_limit: None,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::PredefinedRoleBase],
    }],
    extras: &CardExtras {
        role: Some(RoleKind::Cursed),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
