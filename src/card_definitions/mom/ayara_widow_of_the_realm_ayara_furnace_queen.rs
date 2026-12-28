const SACRIFICED: AmountValue = AmountValue::SacrificeCostManaValueWithBonus(0);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    activated: &[
        ActivatedAbility {
            cost: ActivationCost {
                tap: true,
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    kinds: 17,
                    ..SacrificeFilter::OTHER_CREATURE
                })),
                ..ActivationCost::ZERO
            },
            targets: one(TargetRule::Union(&[
                TargetRule::Player {
                    opponent_only: true,
                },
                TargetRule::Filtered {
                    base: &TargetRule::Any,
                    predicate: &TargetPredicate::Kinds(256),
                },
            ])),
            program: &[
                Instruction::DamageScaled(SACRIFICED),
                Instruction::GainLifeScaled(PlayerSet::Controller, SACRIFICED),
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            cycling: false,
            sorcery: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            cost: ActivationCost {
                colored: [0, 0, 0, 1, 0, 0],
                generic: 5,
                mana_component: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[
                Instruction::PhyrexianActivationCost(ChoiceColor::Red),
                Instruction::TransformSource,
            ],
            guard: ActivationGuard::Always,
            origin: ActivationOrigin::Battlefield,
            exhaust: false,
            cycling: false,
            sorcery: true,
            once_per_turn: false,
        },
    ],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
