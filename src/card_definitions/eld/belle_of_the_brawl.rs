pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::Creatures(&[CreatureFilter::OTHER_YOURS.with_subtype("Knight")]),
        1,
        0,
    )])],
    ..CardRules::EMPTY
};
