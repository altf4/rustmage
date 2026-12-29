// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Counter target spell unless its controller pays {2}.",
            targets: one(TargetRule::SPELL),
            program: &[Instruction::counter_unless_pay(CounterSubject::Targets, 2)],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(TargetRule::ENCHANTMENT),
            program: &[Instruction::DESTROY],
        },
        SpellMode {
            text: "Target creature has base power and toughness 5/5 until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(5),
                toughness: Some(5),
            }],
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
