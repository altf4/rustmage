// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Draw four cards.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::draw(4)],
        },
        SpellMode {
            text: "Splatter Technique deals 4 damage to each creature and planeswalker.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter::CREATURE_OR_PLANESWALKER]),
                AmountValue::Fixed(4),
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
