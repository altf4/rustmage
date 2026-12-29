pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::VIGILANCE,
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5296),
        1,
    )])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Clue"),
                ..SacrificeFilter::ANY
            })),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(
                0,
                &[ChoiceColor::White, ChoiceColor::Blue, ChoiceColor::Blue],
            ))
        },
        &[
            Instruction::ActivationX,
            Instruction::Draw(PlayerSet::Controller, AmountValue::ChosenX),
            Instruction::GainLife(PlayerSet::Controller, AmountValue::ChosenX),
        ],
    )],
    ..CardRules::EMPTY
};
