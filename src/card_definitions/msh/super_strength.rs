pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::CREATURE)),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::Ward),
        &[Instruction::counter_unless_pay::<1>(
            CounterSubject::Related,
        )],
    )],
    aura: Some(AuraSpec::CREATURE),
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(4, 4),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    ..CardRules::EMPTY
};
