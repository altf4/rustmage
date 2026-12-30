pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    activated: &[ActivatedAbility {
        sorcery: true,
        ..ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::Red])),
            one(TargetRule::OPPOSING_CREATURE),
            &[
                Instruction::GainControlUntilEndTurn,
                Instruction::Untap(Subject::Targets),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HASTE,
                },
            ],
        )
    }],
    ..CardRules::EMPTY
};
