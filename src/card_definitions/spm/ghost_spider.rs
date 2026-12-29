pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLYING
        .union(Keywords::VIGILANCE)
        .union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CastFromExile(&TriggerCondition::SpellCastOrLandPlayed),
        &[Instruction::put_counters(
            Subject::Source,
            CounterKind::PlusOne,
            1,
        )],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            remove: Some((None, 2)),
            ..ActivationCost::ZERO
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
