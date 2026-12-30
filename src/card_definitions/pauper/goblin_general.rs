pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::attacks(&[Instruction::grow_group(
        BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Goblin")]),
        1,
        1,
    )])],
    ..CardRules::EMPTY
};
