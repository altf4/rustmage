// Complete Oracle and pinned XMage behavior; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[Instruction::ExileSmallReturnUntilEndStep],
    ),
    ..CardRules::EMPTY
};
