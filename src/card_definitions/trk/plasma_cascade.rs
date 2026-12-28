// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[Instruction::damage(3), Instruction::discard_up_to_draw(1)],
    ),
    ..CardRules::EMPTY
};
