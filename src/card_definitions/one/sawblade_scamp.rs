pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::Oil,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((Some(CounterKind::Oil), 1)),
            ..ActivationCost::TAP
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    ..CardRules::EMPTY
};
