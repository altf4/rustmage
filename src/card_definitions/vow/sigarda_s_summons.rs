const FORM: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ControlledCreaturesWithCounter(CounterKind::PlusOne),
    condition: None,
    power: Some(LiveStatValue::Fixed(4)),
    toughness: Some(LiveStatValue::Fixed(4)),
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::FLYING,
    cannot_block_subtype: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::ControlledCreatureWithCounterSubtype {
                counter: CounterKind::PlusOne,
                subtype: "Angel",
            },
            StaticAbilityFragment::LiveBase(0, FORM),
            StaticAbilityFragment::LiveKeywords(0, FORM),
        ],
    }],
    extras: &CardExtras {
        live_static_effects: &[FORM],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
