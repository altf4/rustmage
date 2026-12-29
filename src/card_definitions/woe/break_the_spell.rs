// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(32)),
        &[
            Instruction::DestroyThenRememberControlledOrToken,
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ],
    ),
    ..CardRules::EMPTY
};
