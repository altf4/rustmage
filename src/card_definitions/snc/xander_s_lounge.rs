pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    entry: EntryTapped::Always,
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        cycling: true,
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            discard: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        exhaust: false,
        guard: ActivationGuard::Always,
        targets: TargetPlan::NONE,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
