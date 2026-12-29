pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::ExileDepartedSourceCollectEvidenceReturnTapped(4),
    ])],
    ..CardRules::EMPTY
};
