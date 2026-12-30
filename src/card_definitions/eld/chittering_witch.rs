pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::CreateTokens {
        players: PlayerSet::Controller,
        token: Card(5268),
        amount: AmountValue::Opponents,
        tapped: false,
    }])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -2, -2)],
    )],
    ..CardRules::EMPTY
};
