// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Target opponent discards two cards.",
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
                opponent_only: true,
            })),
            program: &[Instruction::Discard(
                PlayerSet::Targeted,
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Creatures your opponents control get -1/-1 until end of turn.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::grow_group(
                BattlefieldGroup::OPPOSING_CREATURES,
                -1,
                -1,
            )],
        },
    ]),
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
