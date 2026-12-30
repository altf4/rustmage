pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::enters_you(EntryPredicate::subtypes(&["Dragon"])),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Gold,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Gold), 1)),
                ..ActivationCost::TAP
            },
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::TAP_ANY_COLOR,
    ],
    ..CardRules::EMPTY
};
