pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::ARTIFACT_OR_CREATURE),
        &[Instruction::DESTROY, Instruction::gain_life(1)],
    ),
    ..CardRules::EMPTY
};
