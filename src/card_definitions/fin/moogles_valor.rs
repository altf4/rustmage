// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::CreateTokens {
                players: PlayerSet::Controller,
                token: Card(5260),
                amount: AmountValue::Stat(StatValue::Count(CountFilter::controlled(CREATURE_KIND))),
                tapped: false,
            },
            Instruction::grant_group(BattlefieldGroup::YOUR_CREATURES, Keywords::INDESTRUCTIBLE),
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
