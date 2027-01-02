pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    keywords: Keywords::FLYING.union(Keywords::HASTE),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InZone {
            zone: TargetZone::Graveyard,
            event: &TriggerCondition::ControlledColorSpellOrPlaneswalkerDamagesOpponent(
                ChoiceColor::Red,
            ),
        },
        &[Instruction::ReturnSourceToHand(TargetZone::Graveyard)],
    )],
    ..CardRules::EMPTY
};
