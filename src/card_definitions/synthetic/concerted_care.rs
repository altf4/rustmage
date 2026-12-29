pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::your_permanent(CREATURE_KIND | ARTIFACT_KIND)),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
        }],
    ),
    extras: &CardExtras {
        adventure_parent: Some(Card(475)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
