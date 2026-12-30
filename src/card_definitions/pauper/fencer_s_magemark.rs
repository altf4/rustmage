const LIVE: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::FIRST_STRIKE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::LiveBonus(0, LIVE),
            StaticAbilityFragment::LiveKeywords(0, LIVE),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[LIVE],
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
