use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MaySacrificeAnyNumber(SacrificeFilter {
                    other: true,
                    ..SacrificeFilter::ANY
                }),
                Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
            ],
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
