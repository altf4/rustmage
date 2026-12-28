pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutCreatureCounters {
            creatures: CreatureSet::YOURS,
            kind: CounterKind::PlusOne,
            amount: 1,
            remember: false,
        }],
    ),
    ..CardRules::EMPTY
};
