pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 4,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::DiscardHandRememberCards(PlayerSet::Controller),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            Instruction::ReturnDiscardedByManaValue {
                kinds: CREATURE_KIND | ARTIFACT_KIND,
                minimum: 1,
                maximum: 3,
            },
        ],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
