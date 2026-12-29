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
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            tap: false,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
        exhaust: false,
        cycling: false,
        guard: ActivationGuard::Always,
    }],
    ..CardRules::EMPTY
};
