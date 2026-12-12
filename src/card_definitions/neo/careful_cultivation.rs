const BONUS: LiveStaticEffect = LiveStaticEffect {
    recipients: LiveStatRecipients::Attached,
    condition: None,
    power: None,
    toughness: None,
    bonus_power: 1,
    bonus_toughness: 3,
    keywords: Keywords::REACH,
    cannot_block_subtype: None,
};
const GROUPS: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 1,
    first_layer: AbilityLayer::Ability,
    fragments: &[
        StaticAbilityFragment::LiveKeywords(0, BONUS),
        StaticAbilityFragment::LiveBonus(0, BONUS),
        StaticAbilityFragment::AttachmentCreatureMana(ManaProduction::Fixed([0, 0, 0, 0, 2, 0])),
    ],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Object {
        zone: TargetZone::Battlefield,
        kinds: 1 | 16,
        relation: -1,
        other: false,
        nonland: false,
        tapped: false,
        min_mana: 0,
        max_mana: u32::MAX,
    })),
    aura: Some(AuraSpec {
        kinds: 1 | 16,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            colored: [0, 0, 0, 0, 1, 0],
            discard: true,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        origin: ActivationOrigin::Hand,
        guard: ActivationGuard::Always,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::CreateTokens {
            token: Card(7500),
            amount: 1,
            tapped: false,
        }],
    }],
    static_groups: GROUPS,
    extras: &CardExtras {
        static_ability_groups: GROUPS,
        live_static_effects: &[BONUS],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
