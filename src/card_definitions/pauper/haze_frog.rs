pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PreventCombatDamageFromOtherCreaturesThisTurn,
    ])],
    ..CardRules::EMPTY
};
