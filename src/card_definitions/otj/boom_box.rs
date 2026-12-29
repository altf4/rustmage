pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        exhaust: false,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 6,
            mana_component: true,
            tap: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Groups(&[
            TargetSpec::up_to(1, TargetRule::ARTIFACT),
            TargetSpec::up_to(1, TargetRule::CREATURE),
            TargetSpec::up_to(1, TargetRule::LAND),
        ]),
        program: &[Instruction::all_targets(TargetMove::Destroy {
            regenerate: true,
        })],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
