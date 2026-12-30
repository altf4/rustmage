// Typed rules from the complete pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::OPPONENT),
        &[Instruction::OpponentPartitionsHiddenLibraryPiles(4)],
    ),
    ..CardRules::EMPTY
};
