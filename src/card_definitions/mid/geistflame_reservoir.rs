pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::PutCounters {
            subject: Subject::Source,
            kind: CounterKind::Charge,
            amount: 1,
        }],
    }],
    activated: &[
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
            program: &[
                Instruction::SourceCounterCost {
                    kind: CounterKind::Charge,
                },
                Instruction::DamageScaled(AmountValue::PaidSourceCounterQuantity(
                    CounterKind::Charge,
                )),
            ],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
        ActivatedAbility {
            origin: ActivationOrigin::Battlefield,
            cost: ActivationCost {
                generic: 1,
                colored: [0, 0, 0, 1, 0, 0],
                mana_component: true,
                tap: true,
                ..ActivationCost::ZERO
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::ExileTopPlay {
                amount: 1,
                next_turn: false,
            }],
            sorcery: false,
            once_per_turn: false,
            exhaust: false,
            cycling: false,
            guard: ActivationGuard::Always,
        },
    ],
    ..CardRules::EMPTY
};
