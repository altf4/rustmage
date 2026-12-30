pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH.union(Keywords::FLYING),
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::OTHER_CREATURE,
        Some(0),
    )])],
    ..CardRules::EMPTY
};
