pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventCombatDamageFromPowerAtMostThisTurn(i128::MAX),
            Instruction::may(1),
            Instruction::LookAtFaceDownCombatCreatures,
        ],
    ),
    ..CardRules::EMPTY
};
