pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    keywords: Keywords::REACH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Ward,
            targets: TargetPlan::NONE,
            program: &[Instruction::CounterUnlessPay {
                cost: generic(1),
                subject: CounterSubject::Related,
                exile: false,
                unpaid_skip: 0,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::OncePerTurn(&TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::AnyOf(&[CastFilter::Creature, CastFilter::Planeswalker]),
                ordinal: None,
            }),
            targets: TargetPlan::NONE,
            program: &[Instruction::VentureIntoDungeon(&[
                Card::from_catalogue_id(8693),
                Card::from_catalogue_id(8694),
                Card::from_catalogue_id(8695),
            ])],
        },
        TriggeredAbility {
            condition: TriggerCondition::DungeonCompleted,
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: Card::from_catalogue_id(5412),
                amount: 1,
                tapped: false,
            }],
        },
    ],

    ..CardRules::EMPTY
};
