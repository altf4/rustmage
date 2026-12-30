pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::BLUE],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::ZERO.with_self_sacrifice(),
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Targets,
        )],
    )],
    ..CardRules::EMPTY
};
