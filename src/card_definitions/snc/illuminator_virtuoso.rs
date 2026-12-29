pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::You,
            spells_only: true,
        },
        &[Instruction::connive(Subject::Source, 1)],
    )],
    ..CardRules::EMPTY
};
