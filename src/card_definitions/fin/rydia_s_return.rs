// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures you control get +3/+3 until end of turn.",
            targets: TargetPlan::NONE,
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                3,
                3,
            )],
        },
        SpellMode {
            text: "Return up to two target permanent cards from your graveyard to your hand.",
            targets: TargetPlan::up_to(2, TargetRule::in_your_graveyard(PERMANENT_KINDS)),
            program: &[Instruction::RETURN_TO_HAND],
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
