pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &object(1 | PLANESWALKER_KIND as u8),
            predicate: &TargetPredicate::Colors(4),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Liliana",
                },
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::LoseLife(PlayerSet::TargetController, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
