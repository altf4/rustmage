pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::enters(&[Instruction::JobSelect { token: Card(5328) }]),
        TriggeredAbility::untargeted(
            TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
            &[Instruction::PutHandCreature],
        ),
    ],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Type,
        fragments: &[
            StaticAbilityFragment::AttachedSubtype("Shaman"),
            StaticAbilityFragment::AttachmentTrigger(1),
        ],
    }],
    ..CardRules::EMPTY
};
