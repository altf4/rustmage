// Direct typed Oracle behavior; full pinned XMage source and dependencies reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 6),
    triggers: &[TriggeredAbility::attacks(&[
        Instruction::ExileEachLibraryTopCastFree,
    ])],
    ..CardRules::EMPTY
};
