pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::NONE,
        program: &[Instruction::JobSelect {
            token: Card::from_catalogue_id(5412),
        }],
    }],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[Instruction::AttachSource],
        targets: one(TargetRule::creature_you_control()),
        origin: ActivationOrigin::Battlefield,
        guard: ActivationGuard::Always,
        sorcery: true,
        cycling: false,
        exhaust: false,
        once_per_turn: false,
    }],
    extras: &CardExtras {
        equipment: Some(EquipmentSpec {
            stats: Stats {
                power: 1,
                toughness: 1,
            },
            keywords: Keywords::MAX_ONE_BLOCKER,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
