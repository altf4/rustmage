pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::CREATURE),
        &[
            Instruction::damage(1),
            Instruction::PreventTargetsBlockingThisTurn,
        ],
    ),
    ..CardRules::EMPTY
};
