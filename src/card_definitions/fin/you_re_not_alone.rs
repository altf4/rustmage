// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE),
        &[
            Instruction::If {
                guard: StepGuard::Expression {
                    value: StatValue::Count(CountFilter::controlled(1)),
                    minimum: Some(3),
                    maximum: None,
                },
                skip: 2,
            },
            Instruction::grow(Subject::Targets, 4, 4),
            Instruction::Skip(1),
            Instruction::grow(Subject::Targets, 2, 2),
        ],
    ),
    triggers: &[],
    activated: &[],
    enters: Counters {
        plus_one: 0,
        minus_one: 0,
        stun: 0,
        loyalty: 0,
        lore: 0,
    },
    entry: EntryTapped::Never,
    keywords: Keywords::NONE,
    ..CardRules::EMPTY
};
