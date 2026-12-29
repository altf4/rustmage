pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, object(1 | PLANESWALKER_KIND)),
        &[Instruction::DamageDivided {
            total: AmountValue::ChosenXWithThresholdMultiplier {
                minimum: 6,
                factor: 2,
            },
            remember_creatures: false,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
