pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target creature you control deals damage equal to its power to target creature an opponent controls.",
            targets: TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::YOUR_CREATURE),
                TargetSpec::one(TargetRule::OPPOSING_CREATURE),
            ]),
            program: &[Instruction::power_damage(&[0], 1)],
        },
        SpellMode {
            text: "Destroy target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::DESTROY],
        },
    ]),
    ..CardRules::EMPTY
};
