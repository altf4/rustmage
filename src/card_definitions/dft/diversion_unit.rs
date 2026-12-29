pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::BLUE).with_self_sacrifice(),
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::counter_unless_pay::<3>(
            CounterSubject::Targets,
        )],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
