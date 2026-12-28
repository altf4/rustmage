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
const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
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
