// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "The owner of target nonland permanent puts it on their choice of the top or bottom of their library.",
            targets: one(TargetRule::NONLAND_PERMANENT),
            program: &[Instruction::OwnerLibrary],
        },
        SpellMode {
            text: "Counter target noncreature spell.",
            targets: one(TargetRule::Spell {
                controller: CastRelation::Any,
                kinds: 0,
                excluded: CREATURE_KIND,
            }),
            program: &[Instruction::Counter],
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
