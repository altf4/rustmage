// Direct Oracle behavior and pinned XMage sources; admission awaits rules tests.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 5),
    keywords: Keywords::TRAMPLE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_OTHER_CREATURE_ENTERS,
        &[Instruction::Grow {
            subject: Subject::Source,
            amount: AmountValue::EnteringPower,
            power: 1,
            toughness: 0,
        }],
    )],
    ..CardRules::EMPTY
};
