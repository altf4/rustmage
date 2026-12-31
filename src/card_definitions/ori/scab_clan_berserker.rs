// Direct typed behavior from the pinned Oracle and XMage sources.
const RENOWN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::RENOWN,
    &[
        Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        Instruction::BecomeRenowned,
    ],
);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[
        RENOWN,
        TriggeredAbility::untargeted(
            // This designation cannot revert for the same incarnation. A departed
            // source still has its last known status for an earlier cast trigger.
            TriggerCondition::When {
                guard: StepGuard::exactly(StatValue::SourceRenowned, 1),
                event: &TriggerCondition::SpellCast {
                    relation: CastRelation::Opponent,
                    filter: CastFilter::Noncreature,
                    ordinal: None,
                },
            },
            &[Instruction::damage_players(PlayerSet::CastingPlayer, 2)],
        ),
    ],
    ..CardRules::EMPTY
};
