pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Artifact,
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::Charge, 1),
        ],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Charge), 3)),
            ..ActivationCost::ZERO
        },
        &[Instruction::create_tokens(Card(5273), 1)],
    )],
    ..CardRules::EMPTY
};
