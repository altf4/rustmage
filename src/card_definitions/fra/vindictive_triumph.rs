// Complete Oracle and pinned XMage behavior; gated pending validation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | PLANESWALKER_KIND)),
        &[Instruction::ExileSmallReturnUntilEndStep],
    ),
    ..CardRules::EMPTY
};
