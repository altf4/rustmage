pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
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
    keywords: Keywords::FLYING.union(Keywords::FLASH),
    ..CardRules::EMPTY
};
