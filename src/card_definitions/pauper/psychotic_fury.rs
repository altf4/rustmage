pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Filtered {
            base: &TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(0)),
            },
            predicate: &TargetPredicate::ColorCount(ColorCount::OtherThan(1)),
        }),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
            },
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
