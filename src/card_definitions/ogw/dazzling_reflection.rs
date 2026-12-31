pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GainLife(PlayerSet::Controller, AmountValue::TargetCreaturePower),
            Instruction::PreventNextDamageFromTarget,
        ],
    ),
    ..CardRules::EMPTY
};
