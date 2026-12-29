// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InterveningIf {
            guard: StepGuard::CreatureDied,
            event: &TriggerCondition::YOUR_END_STEP,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "You gain 2 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::gain_life(2)],
            },
            SpellMode {
                text: "You draw a card and you lose 1 life.",
                targets: TargetPlan::NONE,
                program: &[Instruction::draw(1), Instruction::lose_life(1)],
            },
        ])],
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
