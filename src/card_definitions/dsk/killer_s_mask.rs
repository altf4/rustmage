const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::AttachmentKeywords(Keywords::MENACE)],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ManifestDread,
        Instruction::AttachSourceTo(AttachmentRecipient::LastManifested),
    ])],
    activated: &[ActivatedAbility::equip(generic(2))],
    static_groups: GROUPS,
    ..CardRules::EMPTY
};
