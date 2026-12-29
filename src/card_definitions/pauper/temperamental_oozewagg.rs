const GRANT: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::ModifiedCreaturesYouControl,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 0,
    bonus_toughness: 0,
    keywords: Keywords::TRAMPLE,
    cannot_block_subtype: None,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::Adapt(2)],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::LiveKeywords(0, GRANT)],
    }],
    extras: &CardExtras {
        live_static_effects: &[GRANT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
