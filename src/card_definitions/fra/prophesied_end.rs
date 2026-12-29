// Authored from the pinned Oracle and complete XMage implementation; awaiting rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::DESTROY,
            Instruction::DrawTargetControllerIfNotAttacking,
        ],
    ),
    ..CardRules::EMPTY
};
