pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    extras: &CardExtras {
        borrows_exiled_activations: true,
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 1, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        sorcery: false,
        targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
        program: &[
            Instruction::ExileAndBorrowActivatedAbilities,
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
