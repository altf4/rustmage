// Flash and the mandatory other-controlled creature-or-Vehicle entry target.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 2),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::Filtered {
            base: &TargetRule::CreatureOrVehicle(CastRelation::You),
            predicate: &TargetPredicate::OtherThanSource,
        }),
        program: &[Instruction::grow(Subject::Targets, 2, 2)],
    }],
    ..CardRules::EMPTY
};
