pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::AnyOf(&[
                CastFilter::Subtype("Spirit"),
                CastFilter::Subtype("Arcane"),
            ]),
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Ki,
                amount: 1,
            },
        ],
    }],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        cost: ActivationCost {
            tap: true,
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::ManaValueAtMost {
            base: &TargetRule::Creature,
            amount: AmountValue::PaidSourceCounterQuantity(CounterKind::Ki),
            maximum: None,
        }),
        program: &[
            Instruction::SourceCounterCost {
                kind: CounterKind::Ki,
            },
            Instruction::ReturnToHand,
        ],
        once_per_turn: false,
        sorcery: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
