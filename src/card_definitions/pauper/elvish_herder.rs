pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Green])),
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::TRAMPLE,
        }],
    )],
    ..CardRules::EMPTY
};
