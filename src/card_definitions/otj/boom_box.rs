pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana_and_tap(generic(6)).with_self_sacrifice(),
        TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::ARTIFACT),
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::LAND),
        ]),
        &[Instruction::all_targets(TargetMove::Destroy {
            regenerate: true,
        })],
    )],
    ..CardRules::EMPTY
};
