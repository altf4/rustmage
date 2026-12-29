const RETURN: TriggeredAbility = TriggeredAbility::untargeted(
    TriggerCondition::BattlefieldDeparture(DepartureRule {
        subject: DepartureSubject::SelfOnly,
        destinations: &[crate::engine::Zone::Graveyard, crate::engine::Zone::Exile],
        ..DepartureRule::ANY
    }),
    &[
        Instruction::may_if(OptionalCondition::DepartedSourceInGraveyardOrExile, 1),
        Instruction::PutDepartedSourceNthFromTop(3),
    ],
);

const ZOMBIE_WARRIOR: Card = Card::from_catalogue_id(11160);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(3, 6),
    keywords: Keywords::DOUBLE_STRIKE,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Creature,
                ordinal: None,
            },
            &[Instruction::create_tokens(ZOMBIE_WARRIOR, 1)],
        ),
        RETURN,
    ],
    ..CardRules::EMPTY
};
