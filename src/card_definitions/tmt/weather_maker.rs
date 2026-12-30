// Direct typed behavior from complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 2)),
                ..ActivationCost::TAP
            },
            &[Instruction::AddMana(ManaProduction::colorless(2))],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Charge), 3)),
                ..ActivationCost::TAP
            },
            one(TargetRule::Any),
            &[Instruction::damage(3)],
        ),
    ],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Charge,
            1,
        )],
    )],
    ..CardRules::EMPTY
};
