pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::AdditionalTriggers {
            scope: AdditionalTriggerScope::ControlledPermanentEntry,
            condition: StatValue::Fixed(1),
        }],
    }],
    extras: &CardExtras {
        warp: Some(&WarpSpec::fixed(ManaCost::with_symbols(
            1,
            &[ChoiceColor::Blue],
        ))),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
