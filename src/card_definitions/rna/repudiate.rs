pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(TargetRule::Ability), &[Instruction::Counter]),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11373)),
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [0, 1, 0, 0, 1, 0],
            },
            ManaCost {
                generic: 0,
                colored: [0, 2, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
