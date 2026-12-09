pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(6681),
            amount: 1,
            tapped: false,
        }],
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
