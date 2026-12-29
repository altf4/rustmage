// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Slagstorm deals 3 damage to each creature.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_group(
                &[BattlefieldFilter::CREATURE],
                AmountValue::Fixed(3),
            )],
        },
        SpellMode {
            text: "Slagstorm deals 3 damage to each player.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_players(PlayerSet::Each, 3)],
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
