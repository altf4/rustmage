// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::CREATURE_OR_PLANESWALKER),
        &[
            Instruction::damage(3),
            Instruction::If {
                guard: StepGuard::at_least(
                    StatValue::Count(CountFilter {
                        subtype: Some("Raccoon"),
                        ..CountFilter::controlled(0)
                    }),
                    1,
                ),
                skip: 1,
            },
            Instruction::discard_up_to_draw(1),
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
