pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::Expression {
                    value: StatValue::InstantSorcerySpellsCastThisTurn,
                    minimum: Some(3),
                    maximum: None,
                },
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ReturnSource(ReturnSpec::OWNER)],
    }],
    ..CardRules::EMPTY
};
