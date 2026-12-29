pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::draw(1), Instruction::discard(1)],
    )],
    keywords: Keywords::LIFELINK.union(Keywords::DEATHTOUCH),
    ..CardRules::EMPTY
};
