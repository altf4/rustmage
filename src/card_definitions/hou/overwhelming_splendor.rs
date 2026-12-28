const CREATURES: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::EnchantedPlayerCreatures,
    condition: None,
    power: Some(LiveStatValue::Fixed(1)),
    toughness: Some(LiveStatValue::Fixed(1)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Player {
        opponent_only: false,
    })),
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::RemoveLiveAbilities(CREATURES),
                StaticAbilityFragment::LiveBase(0, CREATURES),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[
                StaticAbilityFragment::EnchantedPlayerNonmanaNonloyaltyActivationsProhibited,
            ],
        },
    ],
    extras: &CardExtras {
        enchant_player: true,
        live_static_effects: &[CREATURES],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
