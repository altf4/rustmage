// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[Instruction::DESTROY, Instruction::scry(2)],
    ),

    ..CardRules::EMPTY
};
