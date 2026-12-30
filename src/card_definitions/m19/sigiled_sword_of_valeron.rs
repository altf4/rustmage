pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Knight"),
            StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
            StaticAbilityFragment::attachment_stats(2, 0),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::EquippedAttacks,
        &[Instruction::CreateTokensAttacking {
            token: Card::from_catalogue_id(5259),
            amount: AmountValue::Fixed(1),
            tapped: false,
        }],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
