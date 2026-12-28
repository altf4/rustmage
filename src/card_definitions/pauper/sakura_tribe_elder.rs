pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::search(SearchSpec::to_battlefield(
            SearchFilter::BasicLand,
            1,
            true,
        ))],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
