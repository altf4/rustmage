pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Sum(&[
                AmountValue::Stat(StatValue::ControllerDomain),
                AmountValue::Stat(StatValue::ControllerDomain),
            ]),
        )],
    ),
    ..CardRules::EMPTY
};
