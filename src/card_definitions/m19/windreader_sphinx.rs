pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CreatureAttacksWithKeyword {
            relation: CastRelation::Any,
            keyword: Keywords::FLYING,
        },
        &[Instruction::may(1), Instruction::draw(1)],
    )],
    ..CardRules::EMPTY
};
