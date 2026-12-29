pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::put_group_counters(
            BattlefieldGroup::CREATURES,
            CounterKind::MinusOne,
            2,
        )],
    ),
    ..CardRules::EMPTY
};
