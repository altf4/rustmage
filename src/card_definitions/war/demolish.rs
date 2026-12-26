// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16 | 2)), &[Instruction::Destroy]),
    ..CardRules::EMPTY
};
