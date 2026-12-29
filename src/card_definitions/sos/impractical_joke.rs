// Whole-card typed Oracle behavior; full XMage source pinned beside this file.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(1, object(1 | PLANESWALKER_KIND)),
        &[
            Instruction::DamageCannotBePreventedThisTurn,
            Instruction::damage(3),
        ],
    ),
    ..CardRules::EMPTY
};
