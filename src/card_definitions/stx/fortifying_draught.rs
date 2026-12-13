pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::GainLife(PlayerSet::Controller, 2),
            Instruction::GrowScaled {
                subject: Subject::Targets,
                power: 1,
                toughness: 1,
                amount: AmountValue::LifeGainedThisTurn,
            },
        ],
    ),
    ..CardRules::EMPTY
};
