pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 4),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[Instruction::TakeInitiative(&[
        Card::from_catalogue_id(18710),
    ])])],
    ..CardRules::EMPTY
};
