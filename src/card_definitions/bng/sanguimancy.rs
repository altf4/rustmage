pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawAndLoseLife(AmountValue::Stat(
            StatValue::Devotion(ChoiceColor::Black),
        ))],
    ),
    ..CardRules::EMPTY
};
