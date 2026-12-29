const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::attachment_stats(2, 0),
        StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::NamedEquipmentOnControlledCreature("Bride's Gown"),
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 0,
                    toughness: 2,
                },
                keywords: Keywords::DEATHTOUCH,
            },
        },
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: GROUPS,
    activated: &[ActivatedAbility::equip(generic(2))],
    ..CardRules::EMPTY
};
