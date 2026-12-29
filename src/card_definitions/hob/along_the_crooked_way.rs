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
            targets: one(TargetRule::in_your_graveyard(CREATURE_KIND)),
            program: &[Instruction::RETURN_TO_HAND],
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
        program: &[Instruction::grant_group(
            BattlefieldGroup::Matching(MENACE_RECIPIENTS),
            Keywords::MENACE,
        )],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
