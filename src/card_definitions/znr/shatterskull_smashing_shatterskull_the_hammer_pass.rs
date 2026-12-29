pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE_OR_PLANESWALKER),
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
