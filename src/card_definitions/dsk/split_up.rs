// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy all tapped creatures.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    tapped: Some(true),
                    ..BattlefieldFilter::CREATURE
                }]),
                BattlefieldGroupEffect::Destroy,
            )],
        },
        SpellMode {
            text: "Destroy all untapped creatures.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::affect_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    tapped: Some(false),
                    ..BattlefieldFilter::CREATURE
                }]),
                BattlefieldGroupEffect::Destroy,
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
