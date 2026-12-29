const LAND: TargetRule = object(2);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(LAND),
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
