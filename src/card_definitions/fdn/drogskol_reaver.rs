pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 5),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::LifeGained {
            first_only: false,
            own_turn: false,
        },
        &[Instruction::draw(1)],
    )],
    keywords: Keywords::FLYING
        .union(Keywords::LIFELINK)
        .union(Keywords::DOUBLE_STRIKE),
    ..CardRules::EMPTY
};
