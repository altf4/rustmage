const MENACE_RECIPIENTS: &[BattlefieldFilter] = &[
    BattlefieldFilter {
        subtype: Some("Goblin"),
        ..BattlefieldFilter::YOURS
    },
    BattlefieldFilter {
        subtype: Some("Orc"),
        ..BattlefieldFilter::YOURS
    },
];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 1,
                relation: 0,
                other: false,
                nonland: false,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            }),
            program: &[Instruction::ReturnToHand],
        },
        TriggeredAbility {
            condition: TriggerCondition::CreatureCardLeavesYourGraveyard,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::ensure_army(Card::GoblinArmyToken),
                Instruction::amass(&["Goblin"], 1),
            ],
        },
    ],
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            colored: [0, 0, 1, 0, 0, 0],
            generic: 1,
            alternatives: &[],
            additional: None,
            mana_component: true,
            tap: false,
            sacrifice: false,
            exile_self: false,
            discard: false,
            life: 0,
            remove: None,
            loyalty: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::affect_group(
            MENACE_RECIPIENTS,
            BattlefieldGroupEffect::Grant(Keywords::MENACE),
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
