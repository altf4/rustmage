const CREATURES: AmountValue = AmountValue::MilledGraveyardCardKinds(CREATURE_KIND);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PLAYER),
        &[
            Instruction::Mill(
                PlayerSet::Controller,
                MillAmount::Amount(AmountValue::ChosenX),
            ),
            Instruction::LoseLife(
                PlayerSet::Targeted,
                AmountValue::Sum(&[CREATURES, CREATURES]),
            ),
        ],
    ),
    extras: &CardExtras {
        x_symbols: 1,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
