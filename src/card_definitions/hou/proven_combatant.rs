pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Graveyard,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            generic: 4,
            colored: [0, 2, 0, 0, 0, 0],
            mana_component: true,
            exile_self: true,

            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateEternalizedSourceCopy],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
    }],
    ..CardRules::EMPTY
};
