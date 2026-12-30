pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Any,
            other: true,
            predicate: EntryPredicate::kinds(CREATURE_KIND),
        },
        &[Instruction::lose_life(1)],
    )],
    ..CardRules::EMPTY
};
