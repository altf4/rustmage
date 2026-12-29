pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[Instruction::cannot_be_blocked(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
