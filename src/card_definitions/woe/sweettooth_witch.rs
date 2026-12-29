pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card(5246),
        1,
    )])],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter::FOOD)),
            ..ActivationCost::mana(generic(2))
        },
        one(TargetRule::PLAYER),
        &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    )],
    ..CardRules::EMPTY
};
