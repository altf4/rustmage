pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec::CREATURE),
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::attachment_stats(1, 2),
        ],
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEntersIfCastDuringOwnMainPhase,
        targets: TargetPlan::NONE,
        program: &[Instruction::GrantKeywords {
            subject: Subject::Attached,
            keywords: Keywords::LIFELINK,
        }],
    }],
    ..CardRules::EMPTY
};
