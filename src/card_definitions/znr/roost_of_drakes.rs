const DRAKE: Card = Card::from_catalogue_id(5339);
const CREATE_DRAKE: &[Instruction] = &[Instruction::create_tokens(DRAKE, 1)];

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(TriggerCondition::SelfKicked, CREATE_DRAKE),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::You,
                filter: CastFilter::Kicked,
                ordinal: None,
            },
            CREATE_DRAKE,
        ),
    ],
    extras: &CardExtras {
        kicker_cost: Some(ManaCost::with_symbols(2, &[ChoiceColor::Blue])),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
