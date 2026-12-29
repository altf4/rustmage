const SHRINES: AmountValue = AmountValue::Stat(StatValue::Count(CountFilter {
    zone: CountZone::Battlefield,
    relation: 0,
    kind: 0,
    exclude: 0,
    subtype: Some("Shrine"),
    basic: false,
    other: false,
    cards_only: false,
}));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_FIRST_MAIN,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::may(2),
            Instruction::Draw(PlayerSet::Controller, SHRINES),
            Instruction::discard(1),
        ],
    }],
    ..CardRules::EMPTY
};
