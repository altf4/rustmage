pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec::one(TargetRule::your_permanent(0)),
            TargetSpec::one(TargetRule::opposing_permanent(0)),
        ]),
        &[Instruction::all_targets(TargetMove::Hand)],
    ),
    ..CardRules::EMPTY
};
