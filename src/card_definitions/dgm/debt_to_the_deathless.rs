pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrainLife {
            amount: AmountValue::ChosenXWithThresholdMultiplier {
                minimum: 0,
                factor: 2,
            },
            gain: DrainGain::LifeLost,
        }],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
