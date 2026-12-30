pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            additional: Some(AdditionalCost::DISCARD),
            ..ActivationCost::mana_and_tap(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
        },
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 1, -1),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    )],
    ..CardRules::EMPTY
};
