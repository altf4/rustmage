pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            players: PlayerSet::Controller,
            token: Card(5289),
            amount: AmountValue::Stat(StatValue::Count(CountFilter::in_your_graveyard(
                CREATURE_KIND,
            ))),
            tapped: false,
        }],
    ),
    extras: &CardExtras {
        plot_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
