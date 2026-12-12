// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Scry(2),
            Instruction::Draw(PlayerSet::Controller, 2),
            Instruction::LoseLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};
