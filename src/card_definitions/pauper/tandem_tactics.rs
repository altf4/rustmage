pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 2),
            Instruction::gain_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
