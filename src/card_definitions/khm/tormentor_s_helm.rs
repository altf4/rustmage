pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedCreatureBecomesBlocked,
        &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(1)),
            players: Some(PlayerSet::EventPlayer),
        }],
    )],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    ..CardRules::EMPTY
};
