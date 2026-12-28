// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Each player sacrifices a creature token of their choice.",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[Instruction::sacrifice(
                    PlayerSet::Each,
                    SacrificeFilter {
                        tokens: Some(true),
                        ..SacrificeFilter::CREATURE
                    },
                    1,
                )],
            },
            SpellMode {
                text: "Each player sacrifices a nontoken creature of their choice.",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[Instruction::sacrifice(
                    PlayerSet::Each,
                    SacrificeFilter {
                        tokens: Some(false),
                        ..SacrificeFilter::CREATURE
                    },
                    1,
                )],
            },
            SpellMode {
                text: "Each player sacrifices an enchantment of their choice.",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[Instruction::sacrifice(
                    PlayerSet::Each,
                    SacrificeFilter {
                        kinds: 32,
                        ..SacrificeFilter::ANY
                    },
                    1,
                )],
            },
        ])],
    }],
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
