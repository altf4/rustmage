pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::create_tokens(Card(5682), 1),
            Instruction::DrawScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::DistinctControlledCreatureTokenNames),
            ),
        ],
    ),
    ..CardRules::EMPTY
};
