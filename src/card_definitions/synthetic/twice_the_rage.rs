pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(4731)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
