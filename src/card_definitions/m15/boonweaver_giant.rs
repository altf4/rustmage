pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::may(1),
        Instruction::SearchGraveyardHandAndOrLibraryAttachedToSource(SearchFilter::Subtype("Aura")),
    ])],
    ..CardRules::EMPTY
};
