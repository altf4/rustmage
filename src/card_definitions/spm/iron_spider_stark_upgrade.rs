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
        ActivatedAbility::tap(&[Instruction::put_group_counters(
            BattlefieldGroup::ControlledPermanents(ARTIFACT_CREATURE_OR_VEHICLE),
            CounterKind::PlusOne,
            1,
        )]),
        ActivatedAbility::untargeted(
            ActivationCost {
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
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
