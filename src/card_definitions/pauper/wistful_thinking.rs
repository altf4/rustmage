pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::Draw(PlayerSet::Targeted, AmountValue::Fixed(2)),
            Instruction::Discard(PlayerSet::Targeted, AmountValue::Fixed(4)),
        ],
    ),
    ..CardRules::EMPTY
};
