pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(65)), &[Instruction::Damage(4)]),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 0, 0, 1, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
