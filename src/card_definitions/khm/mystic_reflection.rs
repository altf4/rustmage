pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::NextEntryCohortCopiesTarget { kinds: 1 | 64 }],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost {
            generic: 0,
            colored: [0, 1, 0, 0, 0, 0],
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
