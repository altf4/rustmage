pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    keywords: Keywords::DEFENDER,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::graveyard(0, TargetRelation::Any)),
        program: &[Instruction::BottomLibrary],
        sorcery: false,
        exhaust: false,
        cycling: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
