// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(16 | 32)),
        &[Instruction::Destroy, Instruction::draw(1)],
    ),
    ..CardRules::EMPTY
};
