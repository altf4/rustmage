const GRAVEYARD_CREATURES: StatValue = StatValue::Count(CountFilter {
    zone: CountZone::Graveyard,
    relation: 0,
    kind: 1,
    exclude: 0,
    subtype: None,
    other: false,
    basic: false,
    cards_only: true,
});

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(6, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Player {
            opponent_only: true,
        }),
        program: &[Instruction::DamageScaled(AmountValue::Stat(
            GRAVEYARD_CREATURES,
        ))],
    }],
    ..CardRules::EMPTY
};
