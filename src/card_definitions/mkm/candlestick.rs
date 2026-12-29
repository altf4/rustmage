pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Granted(&TriggerCondition::SelfAttacks),
        &[Instruction::surveil(2)],
    )],
    activated: &[
        ActivatedAbility::untargeted(
            ActivationCost::mana(generic(2)).with_self_sacrifice(),
            &[Instruction::draw(1)],
        ),
        ActivatedAbility::equip(generic(2)),
    ],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 1),
            StaticAbilityFragment::AttachmentTrigger(0),
        ],
    }],
    ..CardRules::EMPTY
};
