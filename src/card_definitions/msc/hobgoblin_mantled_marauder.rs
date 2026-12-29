pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::grow(Subject::Source, 2, 0)],
    )],
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    ..CardRules::EMPTY
};
