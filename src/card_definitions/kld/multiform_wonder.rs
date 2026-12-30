const PAY_ENERGY: Instruction = Instruction::ActivationPlayerCounterCost(PlayerCounterCost {
    kind: PlayerCounterKind::Energy,
    amount: 1,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::enters(&[
        Instruction::PutPlayerCountersScaled {
            players: PlayerSet::Controller,
            kind: PlayerCounterKind::Energy,
            amount: AmountValue::Fixed(3),
        },
    ])],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[
                PAY_ENERGY,
                Instruction::ChooseGrantKeywords {
                    subject: Subject::Source,
                    choices: &[Keywords::FLYING, Keywords::VIGILANCE, Keywords::LIFELINK],
                },
            ],
        ),
        ActivatedAbility::untargeted(
            ActivationCost::ZERO,
            &[
                PAY_ENERGY,
                Instruction::may(2),
                Instruction::grow(Subject::Source, 2, -2),
                Instruction::Skip(1),
                Instruction::grow(Subject::Source, -2, 2),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
