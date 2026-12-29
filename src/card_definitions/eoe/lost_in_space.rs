pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::OwnerLibrary, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
