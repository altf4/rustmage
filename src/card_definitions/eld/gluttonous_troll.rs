pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5246),
        amount: AmountValue::Opponents,
        tapped: false,
    }])],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                nonland: true,
                other: true,
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Green]))
        },
        &[Instruction::grow(Subject::Source, 2, 2)],
    )],
    ..CardRules::EMPTY
};
