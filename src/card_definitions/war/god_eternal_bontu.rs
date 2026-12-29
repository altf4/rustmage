use crate::engine::Zone;

// Direct typed behavior from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(5, 6),
    keywords: Keywords::MENACE,
    triggers: &[
        TriggeredAbility::enters(&[
            Instruction::MaySacrificeAnyNumber(SacrificeFilter {
                other: true,
                ..SacrificeFilter::ANY
            }),
            Instruction::Draw(PlayerSet::Controller, AmountValue::MovedCount),
        ]),
        TriggeredAbility::untargeted(
            TriggerCondition::BattlefieldDeparture(DepartureRule {
                subject: DepartureSubject::SelfOnly,
                destinations: &[Zone::Graveyard, Zone::Exile],
                ..DepartureRule::ANY
            }),
            &[
                Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
                Instruction::PutDepartedSourceNthFromTop(3),
            ],
        ),
    ],
    ..CardRules::EMPTY
};
