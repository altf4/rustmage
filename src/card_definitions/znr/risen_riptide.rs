pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(0, 5),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::Kicked,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::SetBaseStats {
            subject: Subject::Source,
            power: Some(5),
            toughness: Some(5),
        }],
    }],
    ..CardRules::EMPTY
};
