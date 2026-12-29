const BASIC_LANDS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 2,
    exclude: 0,
    subtype: None,
    basic: true,
    other: false,
    cards_only: false,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EACH_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::IfResolvedStatAtLeast {
                value: ResolvedStatValue::ActivePlayerStat(BASIC_LANDS),
                minimum: 2,
                skip: 1,
            },
            Instruction::Skip(1),
            Instruction::damage_players(PlayerSet::Active, 2),
        ],
    }],
    ..CardRules::EMPTY
};
