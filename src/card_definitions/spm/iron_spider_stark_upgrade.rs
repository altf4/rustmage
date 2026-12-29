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
            cost: ActivationCost::TAP,
            program: &[Instruction::put_group_counters(
                BattlefieldGroup::ControlledPermanents(ARTIFACT_CREATURE_OR_VEHICLE),
                CounterKind::PlusOne,
                1,
            )],
            ..ACTIVATION
        },
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::RemovePermanentCounters {
                        amount: printed_nonzero!(2),
                        kind: CounterKind::PlusOne,
                        bearer_kinds: ARTIFACT_KIND,
                    },
                    filter: SacrificeFilter::ANY,
                }),
                ..ActivationCost::mana(generic(2))
            },
            program: &[Instruction::draw(1)],
            ..ACTIVATION
        },
    ],
    ..CardRules::EMPTY
};

const ACTIVATION: ActivatedAbility = ActivatedAbility::untargeted(ActivationCost::ZERO, &[]);
