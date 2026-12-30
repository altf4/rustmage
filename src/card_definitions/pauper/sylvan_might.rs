pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
        ],
    ),
    extras: &CardExtras {
        flashback_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Green; 2])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
