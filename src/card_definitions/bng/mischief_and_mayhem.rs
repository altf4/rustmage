pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, 4, 4)],
    ),
    ..CardRules::EMPTY
};
