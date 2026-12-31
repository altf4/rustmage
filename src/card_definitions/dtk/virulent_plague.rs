const PLAGUE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::CreatureTokens,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: -2,
    bonus_toughness: -2,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,

    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, PLAGUE)],
    }],
    extras: &CardExtras {
        live_static_effects: &[PLAGUE],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
