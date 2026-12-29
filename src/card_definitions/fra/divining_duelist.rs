pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::modal(&[
            SpellMode {
                text: "Tap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Tap(Subject::Targets)],
            },
            SpellMode {
                text: "Untap target creature.",
                targets: one(TargetRule::CREATURE),
                program: &[Instruction::Untap(Subject::Targets)],
            },
            SpellMode {
                text: "Draw a card, then discard a card.",
                targets: TargetPlan::NONE,
                program: &[Instruction::draw(1), Instruction::discard(1)],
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
    keywords: Keywords::FLASH,
    ..CardRules::EMPTY
};
