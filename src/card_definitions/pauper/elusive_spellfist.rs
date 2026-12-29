pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[
            Instruction::grow(Subject::Source, 1, 0),
            Instruction::cannot_be_blocked(Subject::Source),
        ],
    )],
    ..CardRules::EMPTY
};
