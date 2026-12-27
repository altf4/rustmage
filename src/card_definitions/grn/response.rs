pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Creature,
            predicate: &TargetPredicate::AttackingOrBlocking,
        }),
        &[Instruction::Damage(5)],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(11481)),
        cost_alternatives: &[
            ManaCost {
                generic: 0,
                colored: [1, 0, 0, 1, 0, 0],
            },
            ManaCost {
                generic: 0,
                colored: [2, 0, 0, 0, 0, 0],
            },
        ],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
