pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16)), &[Instruction::Exile]),
    extras: &CardExtras {
        cost_alternatives: &[ManaCost {
            colored: [1, 0, 0, 0, 0, 0],
            generic: 1,
        }],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
