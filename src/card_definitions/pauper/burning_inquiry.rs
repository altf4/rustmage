pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Each, AmountValue::Fixed(3)),
            Instruction::DiscardRandom(PlayerSet::Each, 3),
        ],
    ),
    ..CardRules::EMPTY
};
