pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Forest"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
        sorcery: false,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
