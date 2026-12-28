pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    keywords: Keywords::FLASH,
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 3,
        first_layer: AbilityLayer::Modify,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachedSuspectProhibited,
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::UntapAttached,
            Instruction::GrantKeywords {
                subject: Subject::Attached,
                keywords: Keywords::HEXPROOF,
            },
            Instruction::Unsuspect {
                subject: Subject::Attached,
            },
        ],
    }],
    ..CardRules::EMPTY
};
