pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 1),
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        &[Instruction::RequireAllBlockersForSubject {
            subject: Subject::Source,
        }],
    )],
    ..CardRules::EMPTY
};
