pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    keywords: Keywords::PROTECTION_MULTICOLORED,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Enters {
            relation: CastRelation::Opponent,
            other: false,
            predicate: EntryPredicate::NonbasicLand,
        },
        &[Instruction::gain_life(1)],
    )],
    ..CardRules::EMPTY
};
