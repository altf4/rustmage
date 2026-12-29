pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            discard: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::up_to(2, TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::EXILE],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
