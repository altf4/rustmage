pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(12, 12),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::DeployControllerHandCreatures,
    ])],
    ..CardRules::EMPTY
};
