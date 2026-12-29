const GRAVEYARD_PERMANENTS: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1 | 2 | 16 | 32 | 64 | 256,
    exclude: 0,
    subtype: None,
    basic: false,
    other: false,
    cards_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::OPPOSING_CREATURE),
        program: &[Instruction::Grow {
            subject: Subject::Targets,
            amount: AmountValue::Stat(GRAVEYARD_PERMANENTS),
            power: -1,
            toughness: -1,
        }],
    }],
    ..CardRules::EMPTY
};
