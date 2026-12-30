// Direct typed behavior from full pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ReturnNewNonlandPermanents,
    ])],
    ..CardRules::EMPTY
};
