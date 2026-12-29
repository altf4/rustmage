pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(1 | 16)),
        &[Instruction::CreateTemporaryArtifactCopy],
    ),
    ..CardRules::EMPTY
};
