pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(2, TargetRule::OPPOSING_CREATURE),
        &[
            Instruction::PreventTargetAttackAndBlockUntilNextTurn,
            Instruction::PreventTargetActivationsUntilNextTurn,
        ],
    ),
    ..CardRules::EMPTY
};
