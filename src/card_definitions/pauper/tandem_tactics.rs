pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            rule: TargetRule::Creature,
            min: 0,
            max: 2,
        }),
        &[
            Instruction::grow(Subject::Targets, 1, 2),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
