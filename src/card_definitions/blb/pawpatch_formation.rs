// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Destroy target creature with flying.",
            targets: one(TargetRule::Filtered {
                base: &TargetRule::CREATURE,
                predicate: &TargetPredicate::Keyword(Keywords::FLYING),
            }),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Destroy target enchantment.",
            targets: one(object(32)),
            program: &[Instruction::Destroy],
        },
        SpellMode {
            text: "Draw a card. Create a Food token.",
            targets: TargetPlan::NONE,
            program: &[
                Instruction::draw(1),
                Instruction::create_tokens(Card(5246), 1),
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
