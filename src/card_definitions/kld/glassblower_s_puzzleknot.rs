const SCRY_AND_ENERGY: &[Instruction] = &[
    Instruction::scry(2),
    Instruction::PutPlayerCountersScaled {
        players: PlayerSet::Controller,
        kind: PlayerCounterKind::Energy,
        amount: AmountValue::Fixed(2),
    },
];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(SCRY_AND_ENERGY)],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue])).with_self_sacrifice(),
        SCRY_AND_ENERGY,
    )],
    ..CardRules::EMPTY
};
