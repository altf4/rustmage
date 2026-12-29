pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Modal(&[
        SpellMode {
            text: "Fire — {0} — Fire Magic deals 1 damage to each creature.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_group(
                &[BattlefieldFilter::CREATURE],
                AmountValue::Fixed(1),
            )],
        },
        SpellMode {
            text: "Fira — {2} — Fire Magic deals 2 damage to each creature.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_group(
                &[BattlefieldFilter::CREATURE],
                AmountValue::Fixed(2),
            )],
        },
        SpellMode {
            text: "Firaga — {5} — Fire Magic deals 3 damage to each creature.",
            targets: TargetPlan::Single(TargetSpec::NONE),
            program: &[Instruction::damage_group(
                &[BattlefieldFilter::CREATURE],
                AmountValue::Fixed(3),
            )],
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
    mode_costs: Some(&[
        ManaCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 0,
        },
        ManaCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 2,
        },
        ManaCost {
            colored: [0, 0, 0, 0, 0, 0],
            generic: 5,
        },
    ]),
    ..CardRules::EMPTY
};
