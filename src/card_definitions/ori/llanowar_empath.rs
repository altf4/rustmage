pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::scry(2),
        Instruction::RevealTopMoveIf(LibrarySelectionFilter::Kinds(CREATURE_KIND)),
    ])],
    ..CardRules::EMPTY
};
