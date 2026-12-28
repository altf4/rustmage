const ACTIVATION: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: true,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                kinds: 17,
                ..SacrificeFilter::OTHER_CREATURE
            })),
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::Draw(PlayerSet::Controller, 1),
        ],
        ..ACTIVATION
    }],
    ..CardRules::EMPTY
};
