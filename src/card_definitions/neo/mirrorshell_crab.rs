pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 7),
    triggers: &[TriggeredAbility::ward::<3>()],
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Hand,
        ..ActivatedAbility::battlefield(
            ActivationCost {
                discard: true,
                ..ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Blue]))
            },
            one(TargetRule::Union(&[TargetRule::SPELL, TargetRule::ABILITY])),
            &[Instruction::counter_unless_pay::<3>(
                CounterSubject::Targets,
            )],
        )
    }],
    ..CardRules::EMPTY
};
