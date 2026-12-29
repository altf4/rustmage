pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(object(2)),
        &[
            Instruction::Destroy,
            Instruction::affect_group(
                &[BattlefieldFilter::CREATURE],
                BattlefieldGroupEffect::Damage {
                    amount: AmountValue::Fixed(1),
                    players: Some(PlayerSet::Each),
                    target_amount: 0,
                },
            ),
        ],
    ),
    ..CardRules::EMPTY
};
