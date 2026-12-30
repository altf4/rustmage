pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::InterveningIf {
                guard: StepGuard::at_least(StatValue::InstantSorcerySpellsCastThisTurn, 3),
                event: &TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            },
        },
        &[Instruction::ReturnSource(ReturnSpec::OWNER)],
    )],
    ..CardRules::EMPTY
};
