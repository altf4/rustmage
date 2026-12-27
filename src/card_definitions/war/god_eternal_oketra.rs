const RETURN: TriggeredAbility = TriggeredAbility {
    condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
        subject: DepartureSubject::SelfOnly,
        destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
        ..DepartureRule::ANY
    }),
    targets: TargetPlan::NONE,
    program: &[
        Instruction::MayIfDepartedSourceInGraveyardOrExile { skip: 1 },
        Instruction::PutDepartedSourceNthFromTop(3),
    ],
};

const ZOMBIE_WARRIOR: Card = Card::from_catalogue_id(11160);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::CreateTokens {
                token: ZOMBIE_WARRIOR,
                amount: 1,
                tapped: false,
            }],
        },
        RETURN,
    ],
    ..CardRules::EMPTY
};
