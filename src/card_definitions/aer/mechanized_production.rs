pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::your_permanent(16))),
    aura: Some(AuraSpec {
        kinds: 16,
        relation: CastRelation::You,
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::YOUR_UPKEEP,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::CreateCopyToken {
                subject: Subject::Attached,
                amount: 1,
            },
            Instruction::WinIfSameNamedArtifacts { minimum: 8 },
        ],
    }],
    ..CardRules::EMPTY
};
