pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::PreventCombatDamageFromPowerAtMostThisTurn(i128::MAX),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::AllAttackingCreatures),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
