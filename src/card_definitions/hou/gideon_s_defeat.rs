pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            predicate: &TargetPredicate::Colors(colors::WHITE),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Gideon",
                },
                skip: 3,
            },
            Instruction::EXILE,
            Instruction::gain_life(5),
            Instruction::Skip(1),
            Instruction::EXILE,
        ],
    ),
    ..CardRules::EMPTY
};
