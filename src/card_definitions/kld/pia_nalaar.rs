pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5266),
        1,
    )])],
    activated: &[
        ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red])),
            one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Kinds(ARTIFACT_KIND),
            }),
            &[Instruction::grow(Subject::Targets, 1, 0)],
        ),
        ActivatedAbility::battlefield(
            ActivationCost {
                additional: Some(AdditionalCost::sacrifice(SacrificeFilter::ARTIFACT)),
                ..ActivationCost::mana(generic(1))
            },
            one(TargetRule::CREATURE),
            &[Instruction::prevent_blocking(Subject::Targets)],
        ),
    ],
    ..CardRules::EMPTY
};
