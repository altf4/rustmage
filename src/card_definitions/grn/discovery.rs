pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::surveil(2), Instruction::draw(1)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card(11516)),
        cost_alternatives: &[
            ManaCost {
                colored: [0, 1, 0, 0, 0, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 1, 0, 0, 0],
                generic: 1,
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
