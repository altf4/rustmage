// Direct Oracle and pinned XMage rules; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::NONLAND_PERMANENT),
        &[Instruction::OwnerLibraryTopOrBottomDamage(2)],
    ),
    ..CardRules::EMPTY
};
