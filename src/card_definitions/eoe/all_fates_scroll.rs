pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[
        ActivatedAbility::TAP_ANY_COLOR,
        ActivatedAbility::untargeted(
            ActivationCost::mana_and_tap(generic(7)).with_self_sacrifice(),
            &[Instruction::Draw(
                PlayerSet::Controller,
                AmountValue::Stat(StatValue::DistinctNames(CountFilter::controlled(LAND_KIND))),
            )],
        ),
    ],
    ..CardRules::EMPTY
};
