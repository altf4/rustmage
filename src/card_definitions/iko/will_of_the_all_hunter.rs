pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Blocking,
                skip: 2,
            },
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    activated: &[ActivatedAbility::cycling(generic(2))],
    ..CardRules::EMPTY
};
