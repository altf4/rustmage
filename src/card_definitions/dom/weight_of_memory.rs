// Direct typed behavior from the paired Oracle and pinned XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: false,
        }),
        &[
            Instruction::Draw(PlayerSet::Controller, 3),
            Instruction::Mill(PlayerSet::Targeted, MillAmount::Fixed(3)),
        ],
    ),
    ..CardRules::EMPTY
};
