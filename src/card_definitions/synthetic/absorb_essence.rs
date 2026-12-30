pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::grow(Subject::Targets, 2, 2),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::LIFELINK.union(Keywords::HEXPROOF),
            },
        ],
    ),
    extras: &CardExtras {
        omen_parent: Some(Card(3284)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
