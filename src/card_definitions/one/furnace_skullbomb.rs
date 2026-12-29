const DRAW: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        sacrifice: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[Instruction::draw(1)],
    cycling: false,
    exhaust: false,
    sorcery: false,
    once_per_turn: false,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        DRAW,
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                ..DRAW.cost
            },
            targets: one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::Oil, 2),
                Instruction::draw(1),
            ],
            sorcery: true,
            ..DRAW
        },
    ],
    ..CardRules::EMPTY
};
