// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::NONE),
        &[Instruction::affect_group(
            BattlefieldGroup::Matching(&[
                BattlefieldFilter::CREATURE,
                BattlefieldFilter {
                    subtype: Some("Spacecraft"),
                    ..BattlefieldFilter::ANY
                },
            ]),
            BattlefieldGroupEffect::Exile,
        )],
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
