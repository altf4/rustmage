pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(0, &[ChoiceColor::Blue])],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
