const SHARED: Keywords = Keywords::FIRST_STRIKE
    .union(Keywords::FLYING)
    .union(Keywords::DEATHTOUCH)
    .union(Keywords::DOUBLE_STRIKE)
    .union(Keywords::HASTE)
    .union(Keywords::HEXPROOF_ABILITIES)
    .union(Keywords::INDESTRUCTIBLE)
    .union(Keywords::LIFELINK)
    .union(Keywords::MENACE)
    .union(Keywords::REACH)
    .union(Keywords::SKULK)
    .union(Keywords::TRAMPLE)
    .union(Keywords::VIGILANCE);
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EACH_BEGINNING_OF_COMBAT,
        &[Instruction::ShareControlledCreatureKeywords(SHARED)],
    )],
    ..CardRules::EMPTY
};
