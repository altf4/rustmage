pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(0)), &[Instruction::RETURN_TO_HAND]),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost {
            colored: [0, 2, 0, 0, 0, 0],
            generic: 5,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
