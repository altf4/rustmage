pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::TRAMPLE.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTargeted {
            relation: CastRelation::Opponent,
            spells_only: true,
        },
        &[Instruction::CounterRelatedUnlessDiscard { alternative: None }],
    )],
    ..CardRules::EMPTY
};
