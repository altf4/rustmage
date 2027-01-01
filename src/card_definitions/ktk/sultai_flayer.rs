pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDiesWithMinimumToughness {
            relation: CastRelation::You,
            minimum: 4,
        },
        &[Instruction::gain_life(4)],
    )],
    ..CardRules::EMPTY
};
