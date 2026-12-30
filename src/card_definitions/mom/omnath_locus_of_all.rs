pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::ExpiringManaBecomesBlack],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_FIRST_MAIN,
        &[Instruction::LookTopMayRevealForManaThenHand {
            minimum_colored_symbols: 3,
            amount: 3,
        }],
    )],
    extras: &CardExtras {
        phyrexian_spell_symbol: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
