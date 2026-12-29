pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Spore,
            1,
        )],
    }],

    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                remove: Some((Some(CounterKind::Spore), 3)),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::create_tokens(Card::from_catalogue_id(6979), 1)],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            guard: ActivationGuard::Always,
            cost: ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                    subtype: Some("Saproling"),
                    ..SacrificeFilter::ANY
                })),
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::affect_group(
                &[
                    BattlefieldFilter {
                        subtype: Some("Fungus"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                    BattlefieldFilter {
                        subtype: Some("Saproling"),
                        ..BattlefieldFilter::YOUR_CREATURE
                    },
                ],
                BattlefieldGroupEffect::Grow {
                    power: 1,
                    toughness: 1,
                    amount: AmountValue::Fixed(1),
                },
            )],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
