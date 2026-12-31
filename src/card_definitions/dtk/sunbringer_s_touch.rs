pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Bolster(AmountValue::Stat(StatValue::ControllerHandSize)),
            Instruction::AffectBattlefieldGroup {
                group: BattlefieldGroup::YOUR_CREATURES,
                predicates: &[TargetPredicate::HasCounter(CounterKind::PlusOne)],
                effect: BattlefieldGroupEffect::Grant(Keywords::TRAMPLE),
            },
        ],
    ),
    ..CardRules::EMPTY
};
