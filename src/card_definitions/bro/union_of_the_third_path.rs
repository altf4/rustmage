pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControllerHandSize),
            ),
        ],
    ),

    ..CardRules::EMPTY
};
