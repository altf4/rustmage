// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fulminous Forte deals 1 damage to each creature and planeswalker your opponents control.",
            targets: TargetPlan::NONE,
            program: &[Instruction::damage_group(
                BattlefieldGroup::Matching(&[BattlefieldFilter {
                    kinds: 1 | PLANESWALKER_KIND,
                    ..BattlefieldFilter::OPPONENTS
                }]),
                AmountValue::Fixed(1),
            )],
        },
        SpellMode {
            text: "Fulminous Forte deals 5 damage to target creature or planeswalker.",
            targets: one(object(1 | PLANESWALKER_KIND)),
            program: &[Instruction::damage(5)],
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
