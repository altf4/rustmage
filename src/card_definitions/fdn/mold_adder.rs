// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Colors {
                filter: &CastFilter::Any,
                mask: colors::BLUE | colors::BLACK,
            },
            ordinal: None,
        },
        &[
            Instruction::may(1),
            Instruction::put_counters(Subject::Source, CounterKind::PlusOne, 1),
        ],
    )],
    ..CardRules::EMPTY
};
