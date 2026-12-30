pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::grow_group(
        BattlefieldGroup::Creatures(&[
            CreatureFilter::OTHER_YOURS.with_subtype("Wolf"),
            CreatureFilter::OTHER_YOURS.with_subtype("Werewolf"),
        ]),
        0,
        3,
    )])],
    ..CardRules::EMPTY
};
