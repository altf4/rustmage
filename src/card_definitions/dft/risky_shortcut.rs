// Direct typed obligations reviewed against complete Oracle and pinned XMage.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::draw(2),
            Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
        ],
    ),
    ..CardRules::EMPTY
};
