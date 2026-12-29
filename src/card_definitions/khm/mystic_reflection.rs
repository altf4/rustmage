pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Nonlegendary,
        }),
        &[Instruction::NextEntryCohortCopiesTarget {
            kinds: CREATURE_KIND | PLANESWALKER_KIND,
        }],
    ),
    extras: &CardExtras {
        foretell_cost: Some(ManaCost::with_symbols(0, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
