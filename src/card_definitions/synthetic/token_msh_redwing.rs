// Exact Redwing token: the name is shared across copies for the legend rule.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    deck_limit: None,
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::attacks(&[Instruction::surveil(1)])],
    ..CardRules::EMPTY
};
