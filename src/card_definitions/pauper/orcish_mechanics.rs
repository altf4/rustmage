pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::Any),
        once_per_turn: false,
        sorcery: false,
        exhaust: false,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Damage(2)],
    }],
    ..CardRules::EMPTY
};
