const BONUS: Stats = Stats {
    power: 1,
    toughness: 1,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Modify,
            fragments: &[StaticAbilityFragment::AttachmentStats(BONUS)],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Ability,
            fragments: &[
                StaticAbilityFragment::AttachmentConditionalBonus {
                    condition: StatValue::ControllerTurn,
                    bonus: EquipmentSpec {
                        stats: Stats {
                            power: 0,
                            toughness: 0,
                        },
                        keywords: Keywords::DEATHTOUCH,
                    },
                },
                StaticAbilityFragment::AttachmentConditionalBonus {
                    condition: StatValue::Not(&StatValue::ControllerTurn),
                    bonus: EquipmentSpec {
                        stats: Stats {
                            power: 0,
                            toughness: 0,
                        },
                        keywords: Keywords::REACH,
                    },
                },
            ],
        },
    ],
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
        targets: one(TargetRule::YOUR_CREATURE),
        program: &[Instruction::AttachSource],
        sorcery: true,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
