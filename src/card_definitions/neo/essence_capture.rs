pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::spell(CREATURE_KIND)),
            TargetSpec::up_to(1, TargetRule::YOUR_CREATURE),
        ]),
        &[
            Instruction::Counter,
            Instruction::SelectGroup(1),
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
        ],
    ),
    ..CardRules::EMPTY
};
