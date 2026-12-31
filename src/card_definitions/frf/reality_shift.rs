pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::EXILE,
            Instruction::ManifestLibraryTopForTargetController,
        ],
    ),
    ..CardRules::EMPTY
};
