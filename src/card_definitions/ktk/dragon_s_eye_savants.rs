pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 6),
    extras: &CardExtras {
        reveal_morph: Some(ChoiceColor::Blue),
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTurnedFaceUp,
        targets: one(TargetRule::OPPONENT),
        program: &[Instruction::LookTargetHand],
    }],
    ..CardRules::EMPTY
};
