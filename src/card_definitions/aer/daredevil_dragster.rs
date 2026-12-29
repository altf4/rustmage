pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    extras: &CardExtras {
        vehicle_stats: Some(Stats {
            power: 4,
            toughness: 4,
        }),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceDeclaredAttackOrBlockThisCombat,
            event: &TriggerCondition::AtStep {
                step: TriggerStep::EndCombat,
                relation: CastRelation::Any,
            },
        },
        &[
            Instruction::put_counters(Subject::Source, CounterKind::Velocity, 1),
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Velocity),
                minimum: 2,
                skip: 2,
            },
            Instruction::SacrificeSource,
            Instruction::draw(2),
        ],
    )],
    activated: &[ActivatedAbility::crew::<2>()],
    ..CardRules::EMPTY
};
