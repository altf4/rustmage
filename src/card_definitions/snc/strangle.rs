// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(1 | 64)), &[Instruction::Damage(3)]),
    ..CardRules::EMPTY
};
