// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::draw(3),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
