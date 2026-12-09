const EQUIPPED: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    keywords: Keywords::VIGILANCE,
};
const EQUIPMENT_ABILITIES: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(EQUIPPED.stats),
        StaticAbilityFragment::AttachmentKeywords(EQUIPPED.keywords),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        cycling: false,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: EQUIPMENT_ABILITIES,
    extras: &CardExtras {
        equipment: Some(EQUIPPED),
        static_ability_groups: EQUIPMENT_ABILITIES,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
