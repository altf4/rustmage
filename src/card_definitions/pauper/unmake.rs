pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::CREATURE), &[Instruction::EXILE]),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                colored: [2, 0, 1, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [1, 0, 2, 0, 0, 0],
                generic: 0,
            },
            ManaCost {
                colored: [0, 0, 3, 0, 0, 0],
                generic: 0,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
