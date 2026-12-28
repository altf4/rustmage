// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures you control get +1/+1 until end of turn.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::grow_creatures(CreatureSet::YOURS, 1, 1)],
        },
        SpellMode {
            text: "Creatures you control gain hexproof until end of turn.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::grant_creatures(
                CreatureSet::YOURS,
                Keywords::HEXPROOF,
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
