pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Blue]))
        },
        one(TargetRule::spell(INSTANT_OR_SORCERY)),
        &[Instruction::counter_unless_pay(CounterSubject::Targets, 3)],
    )],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
