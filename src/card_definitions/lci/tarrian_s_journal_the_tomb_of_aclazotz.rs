const OTHER_ARTIFACT_OR_CREATURE: SacrificeFilter = SacrificeFilter {
    kinds: CREATURE_KIND | ARTIFACT_KIND,
    ..SacrificeFilter::OTHER_CREATURE
};

const TAP: ActivatedAbility = ActivatedAbility {
    exhaust: false,
    guard: ActivationGuard::Always,
    origin: ActivationOrigin::Battlefield,
    cycling: false,
    cost: ActivationCost {
        tap: true,
        ..ActivationCost::ZERO
    },
    targets: TargetPlan::NONE,
    program: &[],
    sorcery: false,
    once_per_turn: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(OTHER_ARTIFACT_OR_CREATURE)),
                ..TAP.cost
            },
            program: &[Instruction::draw(1)],
            sorcery: true,
            ..TAP
        },
        ActivatedAbility {
            cost: ActivationCost {
                generic: 2,
                mana_component: true,
                additional: Some(AdditionalCost {
                    kind: EffectChoiceKind::DiscardHand,
                    filter: SacrificeFilter {
                        kinds: 0,
                        other: false,
                        ..OTHER_ARTIFACT_OR_CREATURE
                    },
                }),
                ..TAP.cost
            },
            program: &[Instruction::TransformSource],
            ..TAP
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
