pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::DEATHTOUCH,
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::Black),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::PLAYER),
        program: &[Instruction::LoseLife(
            PlayerSet::Targeted,
            AmountValue::Fixed(2),
        )],
    }],
    ..CardRules::EMPTY
};
