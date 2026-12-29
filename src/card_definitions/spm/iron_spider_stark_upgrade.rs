const ARTIFACT_CREATURE_OR_VEHICLE: &[ControlledPermanentFilter] = &[
    ControlledPermanentFilter {
        all_kinds: CREATURE_KIND | ARTIFACT_KIND,
        ..ControlledPermanentFilter::ANY
    },
    ControlledPermanentFilter {
        subtype: Some("Vehicle"),
        ..ControlledPermanentFilter::ANY
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::VIGILANCE,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                ..ActivationCost::ZERO
            },
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::ControlledPermanents(ARTIFACT_CREATURE_OR_VEHICLE),
                CounterKind::PlusOne,
                1,
            )],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemovePermanentCounters {
                        amount: printed_nonzero!(2),
                        kind: CounterKind::PlusOne,
                        bearer_kinds: ARTIFACT_KIND,
                    },
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::ZERO
            },
            program: &[Instruction::draw(1)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};

const ACTIVATION: ActivatedAbility = ActivatedAbility {
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
    cost: ActivationCost::ZERO,
    targets: TargetPlan::NONE,
    program: &[],
};
