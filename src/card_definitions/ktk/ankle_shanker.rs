pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grant_group(
        BattlefieldGroup::YOUR_CREATURES,
        Keywords::FIRST_STRIKE.union(Keywords::DEATHTOUCH),
    )])],
    ..CardRules::EMPTY
};
