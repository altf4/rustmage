const PARTY_ENTRY: StatValue = StatValue::Sum(&[
    StatValue::OtherSubtypeEnteredThisTurn("Cleric"),
    StatValue::OtherSubtypeEnteredThisTurn("Rogue"),
    StatValue::OtherSubtypeEnteredThisTurn("Warrior"),
    StatValue::OtherSubtypeEnteredThisTurn("Wizard"),
]);
const FULL_PARTY: StepGuard = StepGuard::Expression {
    value: StatValue::PartySize,
    minimum: Some(4),
    maximum: None,
};

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 1),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Ability,
        fragments: &[StaticAbilityFragment::SourceConditionalKeywords {
            condition: PARTY_ENTRY,
            keywords: Keywords::CANT_BE_BLOCKED,
        }],
    }],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: FULL_PARTY,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::BeginCombat,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GrantCreatureAbility {
                filter: CreatureFilter {
                    relation: 0,
                    other: false,
                    subtype: None,
                    keyword: Keywords::NONE,
                    attacking: false,
                    tokens: None,
                    artifact: false,
                },
                ability: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::PlayerDamaged {
                subject: DamageSubject::Source,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        },
    ],
    ..CardRules::EMPTY
};
