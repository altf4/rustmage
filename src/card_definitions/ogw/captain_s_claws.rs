pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::attachment_stats(1, 0)],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedAttacks,
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(18372),
            amount: AmountValue::Fixed(1),
            tapped: true,
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(1))],
    ..CardRules::EMPTY
};
