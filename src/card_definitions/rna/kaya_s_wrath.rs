pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::DestroyCreaturesRememberControllers,
            Instruction::GainLifeScaled(
                PlayerSet::Controller,
                AmountValue::RememberedControllerCount,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
