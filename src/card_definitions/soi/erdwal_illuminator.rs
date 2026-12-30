pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::FirstInvestigateThisTurn,
        &[Instruction::investigate(Card::from_catalogue_id(5296), 1)],
    )],
    ..CardRules::EMPTY
};
