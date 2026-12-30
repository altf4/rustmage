pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::KindsOrLegendary(ENCHANTMENT_KIND),
                skip: 3,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
