pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    activated: &ActivatedAbility::reconfigure(generic(2)),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 1)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SourceOrEquippedCreatureBecomesBlocked,
        &[Instruction::DamageByObject {
            actor: DamageActor::Event(AmountValue::Fixed(1)),
            players: Some(PlayerSet::EventPlayer),
        }],
    )],
    ..CardRules::EMPTY
};
