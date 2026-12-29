pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            tap: true,
            ..ActivationCost::mana(generic(1))
        },
        &[
            Instruction::GainLife(PlayerSet::Controller, AmountValue::SacrificedToughness),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
