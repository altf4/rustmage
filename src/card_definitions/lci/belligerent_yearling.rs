pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::other_enters_you(EntryPredicate::subtypes(&["Dinosaur"])),
        targets: TargetPlan::NONE,
        program: &[
            Instruction::May { skip: 1 },
            Instruction::SetResolvedBaseStats {
                subject: Subject::Source,
                power: Some(ResolvedStatValue::EnteringPower),
                toughness: None,
            },
        ],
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
    keywords: Keywords::TRAMPLE,
    ..CardRules::EMPTY
};
