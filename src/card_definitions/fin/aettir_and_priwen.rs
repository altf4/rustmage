pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(5))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Base,
        fragments: &[StaticAbilityFragment::LiveBase(
            0,
            LiveStaticEffect {
                recipients: LiveStatRecipients::Attached,
                condition: None,
                power: Some(LiveStatValue::ControllerLife),
                toughness: Some(LiveStatValue::ControllerLife),
                bonus_power: 0,
                bonus_toughness: 0,
                keywords: Keywords::NONE,
                cannot_block_subtype: None,
            },
        )],
    }],
    extras: &CardExtras {
        live_static_effects: &[LiveStaticEffect {
            recipients: LiveStatRecipients::Attached,
            condition: None,
            power: Some(LiveStatValue::ControllerLife),
            toughness: Some(LiveStatValue::ControllerLife),
            bonus_power: 0,
            bonus_toughness: 0,
            keywords: Keywords::NONE,
            cannot_block_subtype: None,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
