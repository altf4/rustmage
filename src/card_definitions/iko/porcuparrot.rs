pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    keywords: Keywords::MUTATE,
    extras: &CardExtras {
        mutate: Some(&MutateSpec {
            costs: &[ManaCost::with_symbols(2, &[ChoiceColor::Red])],
            from_graveyard: false,
        }),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Any),
        &[Instruction::damage_amount(AmountValue::SourceMutations)],
    )],
    ..CardRules::EMPTY
};
