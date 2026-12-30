pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::tap(&[
        Instruction::AddMana(ManaProduction::colorless(1)),
        Instruction::put_counters(Subject::Source, CounterKind::Point, 1),
    ])],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::CreatureToController,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
            &[Instruction::RemoveSourceCounterIfAny {
                kind: CounterKind::Point,
                skip: 0,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Creatures {
                    filter: CreatureFilter::YOURS,
                    qualification: DamageQualification::Any,
                },
                combat_only: true,
                opponent_only: true,
                one_or_more: false,
            },
            &[
                Instruction::put_counters(Subject::Source, CounterKind::Point, 1),
                Instruction::IfAmountAtLeast {
                    value: AmountValue::SourceCounterQuantity(CounterKind::Point),
                    minimum: 10,
                    skip: 2,
                },
                Instruction::RemoveAllSourceCounters(CounterKind::Point),
                Instruction::LoseGame(PlayerSet::DamagedPlayer),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
