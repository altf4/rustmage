pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::PutDeathOnLibraryBottom(TriggerObject::Source),
    ])],
    ..CardRules::EMPTY
};
