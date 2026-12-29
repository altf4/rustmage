pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[Instruction::OwnerLibraryNthFromTop(1)],
    ),
    ..CardRules::EMPTY
};
