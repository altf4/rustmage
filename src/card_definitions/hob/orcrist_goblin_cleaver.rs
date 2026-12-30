// Directly authored from full pinned Oracle, XMage and Equipment/Treasure helpers.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ATTACHED_COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::CreateTokensForChosenCreatureType { token: Card(5302) }],
    )],
    activated: &[ActivatedAbility::equip(generic(3))],
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[
            StaticAbilityFragment::attachment_stats(2, 2),
            StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
        ],
    }],
    ..CardRules::EMPTY
};
