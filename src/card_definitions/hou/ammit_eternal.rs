pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesBlocked,
            &[Instruction::LoseLife(
                PlayerSet::EventPlayer,
                AmountValue::Fixed(3),
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: None,
            },
            &[Instruction::put_counters(
                Subject::Source,
                CounterKind::MinusOne,
                1,
            )],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
            &[Instruction::RemoveAllSourceCounters(CounterKind::MinusOne)],
        ),
    ],
    ..CardRules::EMPTY
};
