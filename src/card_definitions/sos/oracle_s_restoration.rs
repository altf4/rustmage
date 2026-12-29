// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::YOUR_CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, 1),
            Instruction::draw(1),
            Instruction::gain_life(1),
        ],
    ),
    ..CardRules::EMPTY
};
