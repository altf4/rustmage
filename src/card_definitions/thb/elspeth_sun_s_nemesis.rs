const fn loyalty(
    change: i32,
    targets: TargetPlan,
    program: &'static [Instruction],
) -> ActivatedAbility {
    ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(change),
            ..ActivationCost::ZERO
        },
        targets,
        program,
        sorcery: true,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }
}

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        loyalty(
            -1,
            TargetPlan::up_to(2, TargetRule::YOUR_CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 1)],
        ),
        loyalty(
            -2,
            TargetPlan::NONE,
            &[Instruction::create_tokens(Card(5241), 2)],
        ),
        loyalty(-3, TargetPlan::NONE, &[Instruction::gain_life(5)]),
    ],
    extras: &CardExtras {
        starting_loyalty: 5,
        escape_cost: Some((
            ManaCost {
                generic: 4,
                colored: [2, 0, 0, 0, 0, 0],
            },
            4,
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
