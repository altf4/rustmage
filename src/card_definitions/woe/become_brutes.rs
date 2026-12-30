pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::between(1, 2, TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::HASTE,
            },
            Instruction::CreateRole {
                token: Card(5330),
                subject: Subject::Targets,
            },
        ],
    ),
    ..CardRules::EMPTY
};
