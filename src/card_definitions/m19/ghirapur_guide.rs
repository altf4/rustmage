pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(2, &[ChoiceColor::Green])),
        one(TargetRule::YOUR_CREATURE),
        &[Instruction::ProhibitBlockerPowerAtMost {
            subject: Subject::Targets,
            maximum: 2,
        }],
    )],
    ..CardRules::EMPTY
};
