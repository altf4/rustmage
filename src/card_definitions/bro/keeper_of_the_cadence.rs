pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(28, TargetRelation::Any)),
        program: &[Instruction::BottomLibrary],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        sorcery: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
