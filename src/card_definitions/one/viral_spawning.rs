pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(6681), 1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        flashback_condition: Some(StatValue::AtLeast {
            value: &StatValue::OpponentPoisonCounters,
            minimum: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
