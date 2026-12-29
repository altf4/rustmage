pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: true,
            predicate: EntryPredicate::kinds(CREATURE_KIND),
        },
        &[Instruction::BlinkSourceUntilEndStep],
    )],
    ..CardRules::EMPTY
};
