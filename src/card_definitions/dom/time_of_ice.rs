// Direct typed behavior from the paired Oracle and pinned XMage sources.
const LOCK: &[Instruction] = &[
    Instruction::Tap,
    Instruction::PreventTargetControllerUntapWhileSourceControlled,
];
const OPPOSING_CREATURE: TargetPlan = one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 1,
    relation: 1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
});
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 1 },
            targets: OPPOSING_CREATURE,
            program: LOCK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 2 },
            targets: OPPOSING_CREATURE,
            program: LOCK,
        },
        TriggeredAbility {
            condition: TriggerCondition::Chapter { number: 3 },
            targets: TargetPlan::NONE,
            program: &[Instruction::ReturnBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: Some(true),
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                attacking: false,
                players: None,
            }],
        },
    ],
    ..CardRules::EMPTY
};
