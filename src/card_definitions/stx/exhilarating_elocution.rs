pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::creature_you_control()),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 2),
            Instruction::grow_group(BattlefieldGroup::YourCreaturesExceptTargets, 1, 1),
        ],
    ),
    ..CardRules::EMPTY
};
