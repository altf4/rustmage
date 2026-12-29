// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::LoseLife(PlayerSet::Targeted, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
