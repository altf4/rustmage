// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(2),
            Instruction::draw(2),
            Instruction::lose_life(2),
        ],
    ),
    ..CardRules::EMPTY
};
