pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::Count(CountFilter::battlefield(
                    CastRelation::Any,
                    1,
                ))),
            ),
            Instruction::PreventCombatDamageFromPowerAtMostThisTurn(i128::MAX),
        ],
    ),
    ..CardRules::EMPTY
};
