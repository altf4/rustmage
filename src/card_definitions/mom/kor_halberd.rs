const EQUIPMENT_ABILITIES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(1, 1),
        StaticAbilityFragment::AttachmentKeywords(Keywords::VIGILANCE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(1))],
    static_groups: EQUIPMENT_ABILITIES,
    ..CardRules::EMPTY
};
