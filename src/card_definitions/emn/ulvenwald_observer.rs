pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureDiesWithMinimumToughness {
            relation: CastRelation::You,
            minimum: 4,
        },
        &[Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
