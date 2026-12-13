pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GrantOutsidePlayUntilEndTurn],
    ),
    ..CardRules::EMPTY
};
