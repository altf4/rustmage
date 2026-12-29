// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Agate Assault deals 4 damage to target creature. If that creature would die this turn, exile it instead.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::damage(4), Instruction::ExileIfDiesThisTurn],
        },
        SpellMode {
            text: "Exile target artifact.",
            targets: one(TargetRule::ARTIFACT),
            program: &[Instruction::EXILE],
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
