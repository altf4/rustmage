pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LANDFALL,
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Quest, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            sacrifice: true,
            remove: Some((Some(CounterKind::Quest), 3)),
            ..ActivationCost::ZERO
        },
        &[Instruction::gain_life(8)],
    )],
    ..CardRules::EMPTY
};
