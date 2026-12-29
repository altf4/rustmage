use crate::engine::Zone;

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 5),
    keywords: Keywords::DEATHTOUCH,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[Instruction::SnapshotDoubleCreaturePowerAndGrantKeywords {
                filter: CreatureFilter::OTHER_YOURS,
                keywords: Keywords::VIGILANCE,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            }),
            targets: TargetPlan::NONE,
            program: &[
                Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
                Instruction::PutDepartedSourceNthFromTop(3),
            ],
        },
    ],
    ..CardRules::EMPTY
};
