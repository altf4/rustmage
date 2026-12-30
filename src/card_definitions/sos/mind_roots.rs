// Directly authored from the complete pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[Instruction::DiscardThenPutLand {
            players: PlayerSet::Targeted,
            amount: 2,
            tapped: true,
        }],
    ),
    ..CardRules::EMPTY
};
