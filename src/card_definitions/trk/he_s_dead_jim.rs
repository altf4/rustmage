// Pinned Oracle and XMage: the single target guards the entire spell on resolution.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::DESTROY, Instruction::surveil(1)],
    ),
    ..CardRules::EMPTY
};
