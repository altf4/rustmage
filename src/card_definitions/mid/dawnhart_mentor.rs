pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 4),
    triggers: &[TriggeredAbility::enters(&[Instruction::create_tokens(
        Card::from_catalogue_id(5254),
        1,
    )])],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(StatValue::DistinctControlledCreaturePowers, 3),
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(5, &[ChoiceColor::Green])),
            one(TargetRule::YOUR_CREATURE),
            &[
                Instruction::grow(Subject::Targets, 3, 3),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::TRAMPLE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
