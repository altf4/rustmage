pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::up_to(usize::MAX, TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::FIRST_STRIKE.union(Keywords::VIGILANCE),
            },
        ],
    ),
    extras: &CardExtras {
        additional_target_mana: Some(ManaCost::with_symbols(
            0,
            &[ChoiceColor::Red, ChoiceColor::White],
        )),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
