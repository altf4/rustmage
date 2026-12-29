// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::at_least(
                StatValue::Count(CountFilter::in_your_graveyard(PERMANENT_KINDS)),
                4,
            ),
            event: &TriggerCondition::SelfEnters,
        },
        targets: one(TargetRule::in_your_graveyard(PERMANENT_KINDS)),
        program: &[Instruction::RETURN_TO_HAND],
    }],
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
