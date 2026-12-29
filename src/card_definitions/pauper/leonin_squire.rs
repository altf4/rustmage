pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: ARTIFACT_KIND,
            max_mana: 1,
            ..ObjectTarget::YOUR_GRAVEYARD
        })),
        program: &[Instruction::RETURN_TO_HAND],
    }],
    ..CardRules::EMPTY
};
