pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ReturnRandomMatchingGraveyardCardToHand(CastFilter::Subtype("Zombie")),
    ])],
    ..CardRules::EMPTY
};
