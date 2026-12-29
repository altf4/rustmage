pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(3, TargetRule::CREATURE),
        &[Instruction::PreventTargetsBlockingThisTurn],
    ),
    ..CardRules::EMPTY
};
