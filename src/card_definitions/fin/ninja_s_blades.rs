pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::JobSelect { token: Card(5328) }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::COMBAT_DAMAGE_TO_PLAYER),
            &[Instruction::draw(1), Instruction::DiscardManaValueLifeLoss],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Ninja"),
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
