// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::LANDFALL,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Tap target creature an opponent controls.",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Untap target creature you control.",
                targets: one(TargetRule::YOUR_CREATURE),
                program: &[Instruction::Untap(Subject::Targets)],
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
