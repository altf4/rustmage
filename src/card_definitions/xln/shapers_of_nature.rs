// Direct typed rules from the pinned Oracle and XMage sources.
const ACTIVATE: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    cycling: false,
    once_per_turn: false,
    exhaust: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                generic: 3,
                colored: [0, 0, 0, 0, 1, 0],
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Creature),
            program: &[Instruction::PutCounters {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
            ..ACTIVATE
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                colored: [0, 1, 0, 0, 0, 0],
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemoveCreatureCounter(CounterKind::PlusOne),
                    filter: SacrificeFilter::CREATURE,
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
            ..ACTIVATE
        },
    ],
    ..CardRules::EMPTY
};
