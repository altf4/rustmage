pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::opposing_permanent(
            CREATURE_KIND | PLANESWALKER_KIND,
        )),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Colors(colors::BLACK),
                skip: 2,
            },
            Instruction::EXILE,
            Instruction::Skip(1),
            Instruction::PhaseOut(Subject::Targets),
        ],
    ),

    ..CardRules::EMPTY
};
