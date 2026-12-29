// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Union(&[
            TargetRule::CreatureOrVehicle(CastRelation::Any),
            TargetRule::Filtered {
                base: &TargetRule::LAND,
                predicate: &TargetPredicate::Nonbasic,
            },
        ])),
        &[Instruction::EXILE, Instruction::scry(1)],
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
