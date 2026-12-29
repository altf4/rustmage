pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Foreshadow,
            1,
        )],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost {
                remove: Some((Some(CounterKind::Foreshadow), 8)),
                ..ActivationCost::ZERO
            },
            &[Instruction::create_tokens(
                Card::from_catalogue_id(10085),
                1,
            )],
        ),
        ActivatedAbility::cycling(generic(2)),
    ],
    ..CardRules::EMPTY
};
