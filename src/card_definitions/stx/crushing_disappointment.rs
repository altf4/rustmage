pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::LoseLife(PlayerSet::Each, AmountValue::Fixed(2)),
            Instruction::draw(2),
        ],
    ),
    ..CardRules::EMPTY
};
