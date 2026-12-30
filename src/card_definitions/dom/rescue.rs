// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(0)),
        &[Instruction::RETURN_TO_HAND],
    ),
    ..CardRules::EMPTY
};
