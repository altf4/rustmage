const CREATURES: AmountValue = AmountValue::Stat(StatValue::CONTROLLER_CREATURES);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(ManaCost::with_symbols(3, &[ChoiceColor::White]))
                .with_self_sacrifice(),
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Sum(&[CREATURES, CREATURES]),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
