pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRememberPlayers(AmountValue::Fixed(2)),
            Instruction::IfDealtDamageToPlayer { skip: 1 },
            Instruction::scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
