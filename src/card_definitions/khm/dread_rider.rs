pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 7),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::ExileGraveyardCards(1),
                filter: SacrificeFilter::CREATURE,
            }),
            tap: true,
            ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Black]))
        },
        one(TargetRule::OPPONENT),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(3),
        )],
    )],
    ..CardRules::EMPTY
};
