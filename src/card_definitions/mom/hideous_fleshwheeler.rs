pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 5),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfTransforms,
        targets: one(TargetRule::Object(ObjectTarget {
            kinds: PERMANENT_KINDS,
            max_mana: 2,
            ..ObjectTarget::GRAVEYARD
        })),
        program: &[Instruction::return_targets(ReturnSpec::YOUR_CONTROL)],
    }],
    ..CardRules::EMPTY
};
