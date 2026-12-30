pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::BLACK),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Liliana",
                },
                skip: 3,
            },
            Instruction::DESTROY,
            Instruction::LoseLife(PlayerSet::TargetController, AmountValue::Fixed(3)),
            Instruction::Skip(1),
            Instruction::DESTROY,
        ],
    ),
    ..CardRules::EMPTY
};
