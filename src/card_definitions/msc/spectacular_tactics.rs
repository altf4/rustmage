// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Put a +1/+1 counter on target creature you control. It gains hexproof until end of turn.",
            targets: one(TargetRule::YOUR_CREATURE),
            program: &[
                Instruction::put_counters(Subject::Targets, CounterKind::PlusOne, 1),
                Instruction::GrantKeywords {
                    subject: Subject::Targets,
                    keywords: Keywords::HEXPROOF,
                },
            ],
        },
        SpellMode {
            text: "Destroy target creature with power 4 or greater.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::PowerAtLeast(4),
            }),
            program: &[Instruction::DESTROY],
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
