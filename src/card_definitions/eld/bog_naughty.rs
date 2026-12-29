pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::SacrificePermanents(1),
                filter: SacrificeFilter::FOOD,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Black]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -3, -3)],
    )],
    ..CardRules::EMPTY
};
