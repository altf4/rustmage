pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::InZone {
                zone: TargetZone::Graveyard,
                event: &TriggerCondition::CreatureEntersFromOrCastFromYourGraveyard,
            },
            &[Instruction::schedule_next(TriggerStep::End, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::Reflexive,
            &[Instruction::ReturnSource(ReturnSpec::OWNER.tapped())],
        ),
    ],
    ..CardRules::EMPTY
};
