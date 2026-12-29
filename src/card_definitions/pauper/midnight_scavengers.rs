pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::May { skip: 1 }, Instruction::ReturnToHand],
    }],
    ..CardRules::EMPTY
};
