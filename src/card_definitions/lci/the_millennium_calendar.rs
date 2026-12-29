pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::OwnUntapStepUntaps,
            &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Time,
                amount: AmountValue::UntapStepCount,
            }],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::StateCounterAtLeast {
                kind: CounterKind::Time,
                minimum: 1000,
            },
            &[
                Instruction::SacrificeAbilitySource,
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(1000)),
            ],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            tap: true,
            ..ActivationCost::mana(generic(2))
        },
        &[Instruction::DoubleCounterKind {
            subject: Subject::Source,
            kind: CounterKind::Time,
        }],
    )],
    ..CardRules::EMPTY
};
