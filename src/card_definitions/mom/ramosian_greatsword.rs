// Directly authored from the pinned Oracle and XMage implementation.
const ATTACHMENT: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 0,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::AttachmentStats(Stats {
            power: 3,
            toughness: 1,
        }),
        StaticAbilityFragment::AttachmentKeywords(Keywords::TRAMPLE),
    ],
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    static_groups: ATTACHMENT,
    extras: &CardExtras {
        static_ability_groups: ATTACHMENT,
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 3,
                toughness: 1,
            },
            keywords: Keywords::TRAMPLE,
        }),
        has_convoke: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
