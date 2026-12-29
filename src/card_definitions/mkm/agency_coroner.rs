pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::OTHER_CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        &[
            Instruction::IfSacrificedSuspected { skip: 2 },
            Instruction::draw(2),
            Instruction::Skip(1),
            Instruction::draw(1),
        ],
    )],
    ..CardRules::EMPTY
};
