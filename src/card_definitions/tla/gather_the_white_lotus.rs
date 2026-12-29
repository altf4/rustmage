// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5272),
                amount: AmountValue::Stat(StatValue::Count(CountFilter {
                    subtype: Some("Plains"),
                    ..CountFilter::controlled(0)
                })),
                tapped: false,
            },
            Instruction::scry(2),
        ],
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
