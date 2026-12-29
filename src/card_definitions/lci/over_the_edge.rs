// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target artifact or enchantment.",
            targets: one(object(16 | 32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Target creature you control explores, then it explores again.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::Explore(Subject::Targets),
                Instruction::Explore(Subject::Targets),
            ],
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
