const BONUS: Stats = Stats {
    power: 2,
    toughness: 1,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::enters(&[
        Instruction::ManifestDread,
        Instruction::AttachSourceTo(AttachmentRecipient::LastManifested),
    ])],
    static_groups: &[StaticAbilityGroup {
        line: 1,
        first_layer: AbilityLayer::Modify,
        fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
    }],
    activated: &[ActivatedAbility::equip(generic(4))],
    ..CardRules::EMPTY
};
