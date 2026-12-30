pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ReturnEventCardToHand,
    ])],
    ..CardRules::EMPTY
};
