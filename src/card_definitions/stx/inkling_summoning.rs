pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::create_tokens(Card::from_catalogue_id(8984), 1)],
    ),
    extras: &CardExtras {
        cost_alternatives: &[
            ManaCost {
                generic: 1,
                colored: [1, 0, 1, 0, 0, 0],
            },
            ManaCost {
                generic: 1,
                colored: [2, 0, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
