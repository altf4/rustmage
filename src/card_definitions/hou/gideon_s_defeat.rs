pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::Creature,
                predicate: &TargetPredicate::AttackingOrBlocking,
            },
            predicate: &TargetPredicate::Colors(1),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Gideon",
                },
                skip: 3,
            },
            Instruction::Exile,
            Instruction::GainLife(PlayerSet::Controller, 5),
            Instruction::Skip(1),
            Instruction::Exile,
        ],
    ),
    ..CardRules::EMPTY
};
