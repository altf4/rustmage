// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(1 | 16 | PLANESWALKER_KIND as u8)),
        &[Instruction::Destroy],
    ),
    ..CardRules::EMPTY
};
