const ELVES: CountFilter = CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Elf"),
    other: false,
    basic: false,
    cards_only: false,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::Modal(&[
            SpellMode {
                text: "Remove counters",
                targets: one(object(0)),
                program: &[Instruction::RemoveTargetCountersForCount(ELVES)],
            },
            SpellMode {
                text: "Weaken an opposing creature",
                targets: one(TargetRule::Object {
                    zone: TargetZone::Battlefield,
                    kinds: 1,
                    relation: 1,
                    other: false,
                    nonland: false,
                    tapped: false,
                    min_mana: 0,
                    max_mana: u32::MAX,
                }),
                program: &[Instruction::GrowScaled {
                    subject: Subject::Targets,
                    amount: AmountValue::Stat(StatValue::Count(ELVES)),
                    power: -1,
                    toughness: -1,
                }],
            },
        ])],
    }],
    ..CardRules::EMPTY
};
