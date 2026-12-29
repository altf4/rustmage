// Typed behavior lifted unchanged from the compiled catalogue. Edit this Rust directly.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::NONE),
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Create a 1/1 black Rat creature token with \"This token can't block.\"",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[Instruction::create_tokens(Card(5323), 1)],
            },
            SpellMode {
                text: "You may sacrifice another creature. If you do, scry 2, then draw a card.",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[
                    Instruction::may_sacrifice(SacrificeFilter::OTHER_CREATURE, 2),
                    Instruction::scry(2),
                    Instruction::draw(1),
                ],
            },
            SpellMode {
                text: "Creatures you control gain menace until end of turn.",
                targets: TargetPlan::Single(TargetSpec::NONE),
                program: &[Instruction::grant_group(
                    BattlefieldGroup::YOUR_CREATURES,
                    Keywords::MENACE,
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
