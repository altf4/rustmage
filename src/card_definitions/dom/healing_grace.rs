pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[TargetSpec::one(TargetRule::Any)]),
        &[
            Instruction::PreventChosenSourceDamageToTarget {
                group: 0,
                amount: 3,
            },
            Instruction::gain_life(3),
        ],
    ),
    ..CardRules::EMPTY
};
