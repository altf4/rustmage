// Directly authored from pinned Oracle and XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
                guard: StepGuard::at_least(StatValue::CreaturesDiedThisTurn, 2),
            },
        },
        &[Instruction::ReturnSource(ReturnSpec::OWNER)],
    )],
    ..CardRules::EMPTY
};
