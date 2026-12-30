pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::mana(ManaCost::with_symbols(3, &[ChoiceColor::White])),
        one(TargetRule::Filtered {
            base: &TargetRule::PERMANENT,
            predicate: &TargetPredicate::Subtype("Human"),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    )],
    ..CardRules::EMPTY
};
