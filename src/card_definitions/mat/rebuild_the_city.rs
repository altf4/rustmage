const LAND: TargetRule = TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 2,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(LAND)),
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Targets,
            amount: 3,
            exceptions: CopyExceptions {
                add_card_types: 1,
                base: Some((3, 3)),
                add_keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
                ..CopyExceptions::NONE
            },
        }],
    ),
    ..CardRules::EMPTY
};
