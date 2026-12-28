pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec {
            min: 0,
            max: 2,
            rule: TargetRule::Creature,
        }),
        &[
            Instruction::Untap,
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    ..CardRules::EMPTY
};
