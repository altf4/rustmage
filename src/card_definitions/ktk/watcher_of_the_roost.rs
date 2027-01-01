pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    keywords: Keywords::FLYING,
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::White),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SelfTurnedFaceUp,
        &[Instruction::gain_life(2)],
    )],
    ..CardRules::EMPTY
};
