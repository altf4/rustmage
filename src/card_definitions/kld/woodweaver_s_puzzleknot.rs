const LIFE_AND_ENERGY: &[Instruction] = &[
    Instruction::gain_life(3),
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Energy,
        amount: AmountValue::Fixed(3),
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(LIFE_AND_ENERGY)],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green]))
            .with_self_sacrifice(),
        LIFE_AND_ENERGY,
    )],
    ..CardRules::EMPTY
};
