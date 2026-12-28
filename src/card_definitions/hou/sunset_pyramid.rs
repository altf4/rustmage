const SCRY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 2,
        mana_component: true,
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::Scry(1)],
    sorcery: false,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Brick, 3)],
        ..CardExtras::EMPTY
    },
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Brick), 1)),
                ..SCRY.cost
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..SCRY
        },
        SCRY,
    ],
    ..CardRules::EMPTY
};
