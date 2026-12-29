pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, object(2)),
        &[Instruction::Tap(Subject::Targets)],
    ),
    ..CardRules::EMPTY
};
