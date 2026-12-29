pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[Instruction::return_controlled(
        SacrificeFilter::CREATURE,
        None,
    )])],
    ..CardRules::EMPTY
};
