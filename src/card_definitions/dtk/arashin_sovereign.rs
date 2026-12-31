pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::dies(&[
        Instruction::may(1),
        Instruction::ChooseDepartedSourceLibraryPosition,
    ])],
    ..CardRules::EMPTY
};
