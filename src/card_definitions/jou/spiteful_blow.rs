pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::CREATURE),
            TargetSpec::one(TargetRule::LAND),
        ]),
        &[Instruction::all_targets(TargetMove::Destroy {
            regenerate: true,
        })],
    ),
    ..CardRules::EMPTY
};
