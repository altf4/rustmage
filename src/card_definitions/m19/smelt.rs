// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(one(object(16)), &[Instruction::Destroy]),
    ..CardRules::EMPTY
};
