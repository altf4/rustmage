const BONUS: EquipmentSpec = EquipmentSpec {
    stats: Stats {
        power: 0,
        toughness: 0,
    },
    keywords: Keywords::NONE,
};
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: one(TargetRule::creature_you_control()),
        program: &[Instruction::AttachSource],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 4,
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
    keywords: Keywords::FLASH,
    static_groups: &[StaticAbilityGroup {
        line: 2,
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
    extras: &CardExtras {
        equipment: Some(BONUS),
        ..CardExtras::EMPTY
    },

    ..CardRules::EMPTY
};
