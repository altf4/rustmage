pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
            ..ActivationCost::ZERO
        },
        &[Instruction::damage_group(
            BattlefieldGroup::CREATURES_WITHOUT_FLYING,
            AmountValue::Fixed(1),
        )],
    )],
    ..CardRules::EMPTY
};
