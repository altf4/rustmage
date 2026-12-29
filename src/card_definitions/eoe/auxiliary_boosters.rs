const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 2),
        StaticAbilityFragment::AttachmentKeywords(Keywords::FLYING),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    triggers: &[TriggeredAbility::enters(&[Instruction::JobSelect {
        token: Card(5309),
    }])],
    activated: &[ActivatedAbility::equip(generic(3))],
    ..CardRules::EMPTY
};
