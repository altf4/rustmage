// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Creature),
        &[Instruction::GrantKeywords {
            subject: Subject::Targets,
            keywords: Keywords::DOUBLE_STRIKE,
        }],
    ),
    extras: &CardExtras {
        split_parent: Some(Card::from_catalogue_id(17686)),
        aftermath: true,

        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
