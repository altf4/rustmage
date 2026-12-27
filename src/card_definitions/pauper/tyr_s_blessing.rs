pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::INDESTRUCTIBLE,
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(16524)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
