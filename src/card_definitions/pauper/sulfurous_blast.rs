pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::IfCastDuringYourMainPhase { skip: 2 },
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(3),
                    players: Some(PlayerSet::Each),
                    target_amount: 0,
                },
            ),
            Instruction::Skip(1),
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(2),
                    players: Some(PlayerSet::Each),
                    target_amount: 0,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
