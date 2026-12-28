// Direct typed rules from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 2,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Subtype("Forest"),
            },
            TargetRule::Filtered {
                base: &TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 96,
                    relation: -1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                },
                predicate: &TargetPredicate::Colors(1 << 4),
            },
        ])),
        &[
            Instruction::IfLiveTarget {
                predicate: LiveTargetPredicate::Kinds(64),
                skip: 4,
            },
            Instruction::IfSubjectSubtype {
                subject: Subject::Targets,
                subtype: "Nissa",
                skip: 3,
            },
            Instruction::Destroy,
            Instruction::Draw(PlayerSet::Controller, 1),
            Instruction::Skip(1),
            Instruction::Destroy,
        ],
    ),
    ..CardRules::EMPTY
};
