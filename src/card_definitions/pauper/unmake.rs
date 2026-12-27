pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        &[Instruction::Exile],
    ),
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
