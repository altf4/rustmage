pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantToxicToOtherControlledToxicCreatures {
            amount: 1,
            duration: AnimationDuration::EndOfTurn,
        }],
        sorcery: false,
        cycling: false,
        once_per_turn: true,
        exhaust: false,
    }],
    extras: &CardExtras {
        toxic: 2,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
