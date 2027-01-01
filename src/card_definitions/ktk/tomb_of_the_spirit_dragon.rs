pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[
        ActivatedAbility::TAP_COLORLESS,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(2)),
            &[Instruction::GainLife(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::ControlledColorlessCreatures),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
