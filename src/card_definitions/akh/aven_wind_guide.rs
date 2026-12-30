const TOKENS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ControlledCreatureTokens,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    static_groups: &[StaticAbilityGroup {
        line: 2,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LiveKeywords(0, TOKENS)],
    }],
    extras: &CardExtras {
        live_static_effects: &[TOKENS],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            exile_self: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                4,
                &[ChoiceColor::White, ChoiceColor::Blue],
            ))
        },
        ..rustmage_card_types::engine::embalm::TEMPLATE
    }],
    ..CardRules::EMPTY
};
