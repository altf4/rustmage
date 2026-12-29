pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Target creature an opponent controls gets -1/-1 until end of turn.",
                targets: one(TargetRule::OPPOSING_CREATURE),
                program: &[Instruction::grow(Subject::Targets, -1, -1)],
            },
            SpellMode {
                text: "Destroy target creature an opponent controls that was dealt damage this turn.",
                targets: one(TargetRule::Filtered {
                    base: &TargetRule::OPPOSING_CREATURE,
                    predicate: &TargetPredicate::Damaged,
                }),
                program: &[Instruction::DESTROY],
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
