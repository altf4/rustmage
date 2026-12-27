pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::Ascend,
            Instruction::BoostPlayerCreaturesByAmount {
                players: PlayerSet::Controller,
                amount: AmountValue::Sum(&[
                    AmountValue::Fixed(1),
                    AmountValue::Stat(StatValue::HasCitysBlessing),
                ]),
                keywords: Keywords::NONE,
            },
        ],
    ),
    ..CardRules::EMPTY
};
