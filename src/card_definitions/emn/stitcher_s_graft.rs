pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(3, 3)],
    }],
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EquippedAttacks,
            &[Instruction::PreventNextControllerUntap(Subject::Attached)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SelfBecomesUnattachedFromPermanent,
            &[Instruction::SacrificePermanentSubject(Subject::Event)],
        ),
    ],
    ..CardRules::EMPTY
};
