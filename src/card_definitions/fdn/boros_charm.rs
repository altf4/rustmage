// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Boros Charm deals 4 damage to target player or planeswalker.",
            targets: one(TargetRule::Union(&[
                TargetRule::PLAYER,
                object(PLANESWALKER_KIND),
            ])),
            program: &[Instruction::damage(4)],
        },
        SpellMode {
            text: "Permanents you control gain indestructible until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantPermanentsThisTurn(
                Keywords::INDESTRUCTIBLE,
            )],
        },
        SpellMode {
            text: "Target creature gains double strike until end of turn.",
            targets: one(TargetRule::CREATURE),
            program: &[Instruction::GrantKeywords {
                subject: Subject::Targets,
                keywords: Keywords::DOUBLE_STRIKE,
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
