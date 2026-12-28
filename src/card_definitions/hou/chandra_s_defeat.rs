pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(1 | PLANESWALKER_KIND as u8),
            predicate: &TargetPredicate::Colors(8),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Chandra",
                },
                skip: 3,
            },
            Instruction::Damage(5),
            Instruction::DiscardUpToOneDraw,
            Instruction::Skip(1),
            Instruction::Damage(5),
        ],
    ),
    ..CardRules::EMPTY
};
