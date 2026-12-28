pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[
            Instruction::grow(Subject::Targets, 2, 0),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
        ],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17434)),
        aftermath: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
