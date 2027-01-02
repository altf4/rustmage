pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::PERMANENT),
        &[
            Instruction::GainControlUntilEndTurn,
            Instruction::Untap(Subject::Targets),
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::sacrifice_distinct_types(
                PlayerSet::Each,
                ARTIFACT_KIND | CREATURE_KIND | ENCHANTMENT_KIND | LAND_KIND | PLANESWALKER_KIND,
            ),
        ],
    ),
    extras: &CardExtras {
        split_faces: Some([
            Card::from_catalogue_id(19985),
            Card::from_catalogue_id(19986),
        ]),
        fuse: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
