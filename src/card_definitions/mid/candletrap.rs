const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::DEFENDER,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Aura(one(TargetRule::Creature)),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: BONUS,
    }),
    activated: &[ActivatedAbility {
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 2,
            colored: [1, 0, 0, 0, 0, 0],
            mana_component: true,
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::DistinctControlledCreaturePowers,
            minimum: 3,
        },
        sorcery: false,
        targets: TargetPlan::NONE,
        program: &[Instruction::ExileAttached],
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[StaticAbilityFragment::AttachmentKeywords(BONUS.keywords)],
        },
        StaticAbilityGroup {
            line: 2,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::PreventAttachedCombatDamage],
        },
    ],
    extras: &CardExtras {
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
