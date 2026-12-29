pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost {
                tap: true,
                sacrifice: true,
                ..ActivationCost::mana(generic(7))
            },
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::DistinctNames(CountFilter::controlled(LAND_KIND))),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
