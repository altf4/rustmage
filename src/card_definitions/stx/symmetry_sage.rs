pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::InstantSorceryCastOrCopied(CastRelation::You),
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::SetBaseStats {
            subject: Subject::Targets,
            power: Some(2),
            toughness: None,
        }],
    }],
    keywords: Keywords::FLYING,
    ..CardRules::EMPTY
};
