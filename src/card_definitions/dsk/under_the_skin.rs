// Directly authored from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::ManifestDread,
            Instruction::may_return_from_graveyard(1 | 2 | 16 | 32 | 64 | 256),
        ],
    ),
    ..CardRules::EMPTY
};
