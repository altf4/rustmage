// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::draw(3),
            Instruction::mill(PlayerSet::Targeted, 3),
        ],
    ),
    ..CardRules::EMPTY
};
