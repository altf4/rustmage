pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::damage(5)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11481)),
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Red]),
            ManaCost::with_symbols(0, &[ChoiceColor::White; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
