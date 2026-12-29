pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: 1,
            max_mana: 3,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::ReturnToHand],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
