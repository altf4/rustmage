pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::TAP
            },
            one(TargetRule::CREATURE),
            &[Instruction::grow(Subject::Targets, 2, 2)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::CREATURE)),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Blue; 2]))
            },
            one(TargetRule::spell(CREATURE_KIND)),
            &[Instruction::Counter],
        ),
    ],
    ..CardRules::EMPTY
};
