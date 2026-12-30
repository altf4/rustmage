pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatFromCreaturesWithoutColorThisTurn(
            colors::GREEN,
        )],
    ),
    ..CardRules::EMPTY
};
