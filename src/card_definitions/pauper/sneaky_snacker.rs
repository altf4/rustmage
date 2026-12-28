pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(3),
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSourceToBattlefield { tapped: true }],
    }],
    ..CardRules::EMPTY
};
