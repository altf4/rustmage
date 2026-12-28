pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card(6681), 1)],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
        }),
        flashback_condition: Some(StatValue::AtLeast {
            value: &StatValue::OpponentPoisonCounters,
            minimum: 3,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
