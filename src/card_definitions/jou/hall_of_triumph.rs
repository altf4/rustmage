const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ChosenColorCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 1,
    keywords: Keywords::NONE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::LiveBonus(0, BONUS)],
    }],
    extras: &CardExtras {
        entry_choice: Some(EntryChoiceKind::Color),
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
