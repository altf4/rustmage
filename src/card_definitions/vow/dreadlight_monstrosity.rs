pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    triggers: &[TriggeredAbility::ward::<2>()],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(
            StatValue::Count(CountFilter::exile(CastRelation::You, 0)),
            1,
        ),
        ..ActivatedAbility::untargeted(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Blue; 2])),
            &[Instruction::cannot_be_blocked(Subject::Source)],
        )
    }],
    ..CardRules::EMPTY
};
