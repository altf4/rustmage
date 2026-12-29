pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
                AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                    CREATURE_KIND,
                ))),
            ]),
        )],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
