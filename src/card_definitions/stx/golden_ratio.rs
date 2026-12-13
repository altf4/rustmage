pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DrawScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::DistinctControlledCreaturePowers),
        )],
    ),
    ..CardRules::EMPTY
};
