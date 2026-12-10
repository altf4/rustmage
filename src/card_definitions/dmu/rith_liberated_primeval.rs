const WARD_TWO: &[Instruction] = &[Instruction::CounterUnlessPay {
    cost: ManaCost {
        colored: [0; 6],
        generic: 2,
    },
    subject: CounterSubject::Related,
    exile: false,
    unpaid_skip: 0,
}];
const WARD_DRAGON_GROUP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
    line: 2,
    first_layer: AbilityLayer::Ability,
    fragments: &[StaticAbilityFragment::ControlledPermanentWard {
        filter: ControlledPermanentFilter {
            subtype: Some("Dragon"),
            ..ControlledPermanentFilter::ANY
        },
        other: true,
        ability: 1,
    }],
}];
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::FLYING,
    static_groups: WARD_DRAGON_GROUP,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: WARD_TWO,
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: WARD_TWO,
        },
        TriggeredAbility {
            condition: TriggerCondition::InterveningIf {
                guard: StepGuard::OpponentPermanentDealtExcessDamageThisTurn,
                event: &TriggerCondition::AtStep {
                    step: TriggerStep::End,
                    relation: CastRelation::You,
                    guard: StepGuard::Always,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card(5293),
                amount: 1,
                tapped: false,
            }],
        },
    ],
    ..CardRules::EMPTY
};
