pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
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
