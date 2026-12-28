const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 1,
        toughness: 1,
    },
    keywords: Keywords::VIGILANCE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 2,
            colored: [0, 0, 0, 0, 0, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentStats(BONUS.stats),
                StaticAbilityFragment::AttachmentKeywords(BONUS.keywords),
            ],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentConditionalBonus {
                condition: StatValue::AttachedPermanentHasSubtype("Human"),
                bonus: EquipmentSpec {
                    stats: Stats {
                        power: 1,
                        toughness: 0,
                    },
                    keywords: Keywords::NONE,
                },
            }],
        },
    ],
    extras: &CardExtras {
        equipment: Some(BONUS),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
