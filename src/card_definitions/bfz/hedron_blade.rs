pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureBecomesBlockedByColorless,
        &[Instruction::GrantKeywords {
            subject: Subject::Event,
            keywords: Keywords::DEATHTOUCH,
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
