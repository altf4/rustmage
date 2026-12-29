pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::gain_life(2),
            Instruction::Grow {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
                amount: AmountValue::LifeGainedThisTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
