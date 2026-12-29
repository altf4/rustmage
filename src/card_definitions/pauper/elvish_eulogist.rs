pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::ZERO.with_self_sacrifice(),
        &[Instruction::GainLife(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::Count(CountFilter {
                subtype: Some("Elf"),
                ..CountFilter::in_your_graveyard(0)
            })),
        )],
    )],
    ..CardRules::EMPTY
};
