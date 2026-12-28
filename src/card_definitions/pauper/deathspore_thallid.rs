pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),

    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::Upkeep,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Spore,
            amount: 1,
        }],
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
            targets: one(TargetRule::Creature),
            program: &[Instruction::Grow {
                subject: Subject::Targets,
                power: -1,
                toughness: -1,
            }],
            sorcery: false,
            cycling: false,
            exhaust: false,
            once_per_turn: false,
        },
    ],
    ..CardRules::EMPTY
};
