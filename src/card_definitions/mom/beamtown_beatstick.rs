// Directly authored from the pinned Oracle and XMage implementation.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(1, 0),
            StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE),
        ],
    }],
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::AttachedDealtCombatDamageToPlayerOrBattle,
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
