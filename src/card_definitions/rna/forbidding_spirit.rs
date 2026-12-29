pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::TaxAttacksAgainstControllerUntilNextTurn(2),
    ])],
    ..CardRules::EMPTY
};
