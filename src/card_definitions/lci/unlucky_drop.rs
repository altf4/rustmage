pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::OwnerLibrary(OwnerLibraryChoice::TopOrBottom)],
    ),
    ..CardRules::EMPTY
};
