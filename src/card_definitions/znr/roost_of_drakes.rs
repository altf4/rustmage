const DRAKE: Card = Card::from_catalogue_id(5339);
const CREATE_DRAKE: &[Instruction] = &[Instruction::CreateTokens {
    token: DRAKE,
    amount: 1,
    tapped: false,
}];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfKicked,
            targets: TargetPlan::NONE,
            program: CREATE_DRAKE,
        },
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Kicked,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: CREATE_DRAKE,
        },
    ],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost {
            colored: [0, 1, 0, 0, 0, 0],
            generic: 2,
        }),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
