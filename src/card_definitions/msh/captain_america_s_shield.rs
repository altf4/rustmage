pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::EquippedAttacks,
        targets: one(TargetRule::DEFENDING_CREATURE),
        program: &[Instruction::Tap(Subject::Targets)],
    }],
    activated: &[ActivatedAbility::equip(generic(2))],
    keywords: Keywords::INDESTRUCTIBLE,
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(0, 8),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
        ],
    }],
    ..CardRules::EMPTY
};
