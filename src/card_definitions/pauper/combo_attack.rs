pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::YOUR_CREATURE,
                min: 2,
                max: 2,
            },
            TargetSpec::one(TargetRule::CREATURE),
        ]),
        &[Instruction::power_damage(&[0], 1)],
    ),
    ..CardRules::EMPTY
};
