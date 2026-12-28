pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 1,
        }),
        &[
            Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
            Instruction::gain_life(2),
            Instruction::AdditionalLandPlays(1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
