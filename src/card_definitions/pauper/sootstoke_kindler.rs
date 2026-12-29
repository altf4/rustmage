pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::HASTE,
    extras: &CardExtras {
        cost_alternatives: &[ManaCost::with_symbols(1, &[ChoiceColor::Red])],
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility::battlefield(
        ActivationCost::TAP,
        one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::Colors(colors::BLACK | colors::RED),
        }),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HASTE,
        }],
    )],
    ..CardRules::EMPTY
};
