pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ManifestLibraryTop,
            Instruction::ManifestLibraryTop,
        ],
    ),
    ..CardRules::EMPTY
};
