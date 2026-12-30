// Complete Oracle behavior, checked against pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Any),
        &[
            Instruction::damage(3),
            Instruction::may_discard(1, 1),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
