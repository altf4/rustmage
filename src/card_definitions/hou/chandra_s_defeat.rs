pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE_OR_PLANESWALKER,
            predicate: &TargetPredicate::Colors(colors::RED),
        }),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsWithSubtype {
                    kinds: PLANESWALKER_KIND,
                    subtype: "Chandra",
                },
                skip: 4,
            },
            Instruction::damage(5),
            Instruction::may_discard(1, 1),
            Instruction::draw(1),
            Instruction::Skip(1),
            Instruction::damage(5),
        ],
    ),
    ..CardRules::EMPTY
};
