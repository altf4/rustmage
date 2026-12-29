// Direct typed behavior from complete pinned Oracle and XMage sources.
const MICE: StatValue = StatValue::Count(CountFilter {
    subtype: Some("Mouse"),
    ..CountFilter::controlled(0)
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::TRAMPLE,
            },
            Instruction::If {
                guard: StepGuard::Expression {
                    value: MICE,
                    minimum: Some(1),
                    maximum: None,
                },
                skip: 1,
            },
            Instruction::grow(Subject::Targets, 1, 0),
            Instruction::draw(1),
        ],
    ),
    ..CardRules::EMPTY
};
