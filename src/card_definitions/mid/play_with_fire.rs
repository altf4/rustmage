pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Any)),
        &[
            Instruction::DamageRememberPlayers(2),
            Instruction::IfDealtDamageToPlayer { skip: 1 },
            Instruction::Scry(1),
        ],
    ),
    ..CardRules::EMPTY
};
