pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(2)), &[Instruction::Destroy]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 0, 0, 2, 0, 0],
            generic: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
