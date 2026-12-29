pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::PutTargetsInLibrary(LibraryPosition::TOP)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11235)),
        cost_alternatives: &[
            ManaCost::with_symbols(0, &[ChoiceColor::White, ChoiceColor::Blue]),
            ManaCost::with_symbols(0, &[ChoiceColor::Blue; 2]),
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
