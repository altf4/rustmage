pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PreventCombatDamageFromPowerAtMostThisTurn(
            i128::MAX,
        )],
    ),
    activated: &[ActivatedAbility::cycling(generic(3))],
    ..CardRules::EMPTY
};
