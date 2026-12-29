const TAP: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::AddMana(ManaProduction::Fixed([
        0, 0, 0, 0, 0, 1,
    ]))],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    extras: &CardExtras {
        fixed_entry_counters: &[(CounterKind::Oil, 2)],
        ..CardExtras::EMPTY
    },
    activated: &[
        TAP,
        ActivatedAbility {
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Oil), 1)),
                ..TAP.cost
            },
            targets: one(TargetRule::your_permanent(1 | 16)),
            program: &[Instruction::put_counters(
                Subject::Targets,
                CounterKind::Oil,
                1,
            )],
            sorcery: true,
            ..TAP
        },
    ],
    ..CardRules::EMPTY
};
