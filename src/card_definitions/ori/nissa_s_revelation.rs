pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::scry(5),
            Instruction::RevealTopRememberCreatureStats,
            Instruction::Draw(PlayerSet::Controller, AmountValue::RevealedCreaturePower),
            Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::RevealedCreatureToughness,
            ),
        ],
    ),
    ..CardRules::EMPTY
};
