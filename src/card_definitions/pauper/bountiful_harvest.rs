pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::CONTROLLER_LANDS),
        )],
    ),
    ..CardRules::EMPTY
};
