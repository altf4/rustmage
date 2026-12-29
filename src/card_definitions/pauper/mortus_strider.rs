pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ReturnEventCardToHand,
    ])],
    ..CardRules::EMPTY
};
