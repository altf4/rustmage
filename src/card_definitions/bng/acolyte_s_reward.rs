pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::Any),
        ]),
        &[Instruction::PreventNextDamageToFirstAndDealToSecond(
            AmountValue::Stat(StatValue::Devotion(ChoiceColor::White)),
        )],
    ),
    ..CardRules::EMPTY
};
