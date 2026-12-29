// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Creatures you control get +2/+0 until end of turn.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::grow_group(
                BattlefieldGroup::YOUR_CREATURES,
                2,
                0,
            )],
        },
        SpellMode {
            text: "Create two 1/1 red Goblin creature tokens.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::create_tokens(Card(5324), 2)],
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
