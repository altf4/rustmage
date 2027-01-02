pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 5),
    keywords: Keywords::DEATHTOUCH,
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::RemoveCreatureCounter(CounterKind::PlusOne),
                filter: SacrificeFilter::CREATURE,
            }),
            ..ActivationCost::mana(ManaCost::with_symbols(2, &[]))
        },
        one(TargetRule::CREATURE),
        &[Instruction::grow(Subject::Targets, -1, -1)],
    )],
    ..CardRules::EMPTY
};
