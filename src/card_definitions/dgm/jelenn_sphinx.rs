pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::FLYING.union(Keywords::VIGILANCE),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::OTHER_ATTACKERS,
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
