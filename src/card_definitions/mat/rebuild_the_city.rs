const LAND: TargetRule = TargetRule::LAND;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(LAND),
        &[Instruction::CreateCopyTokenWithExceptions {
            subject: Subject::Targets,
            amount: 3,
            exceptions: CopyExceptions {
                add_card_types: CREATURE_KIND,
                base: Some((3, 3)),
                add_keywords: Keywords::VIGILANCE.union(Keywords::MENACE),
                ..CopyExceptions::NONE
            },
        }],
    ),
    ..CardRules::EMPTY
};
