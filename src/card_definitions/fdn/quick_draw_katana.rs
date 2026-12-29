// Direct typed behavior; complete Oracle and pinned XMage reviewed.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility::equip(generic(2))],
    // Both fragments originate in the same printed continuous ability.
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
            condition: StatValue::ControllerTurn,
            bonus: EquipmentSpec {
                stats: Stats {
                    power: 2,
                    toughness: 0,
                },
                keywords: Keywords::FIRST_STRIKE,
            },
        }],
    }],
    ..CardRules::EMPTY
};
