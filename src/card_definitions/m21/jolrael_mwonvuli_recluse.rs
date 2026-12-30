const HAND_SIZE: ResolvedStatValue = ResolvedStatValue::Stat(StatValue::ControllerHandSize);

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 2),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::CardDrawn {
            relation: CastRelation::You,
            ordinal: Some(2),
        },
        &[Instruction::create_tokens(Card::from_catalogue_id(9301), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(4, &[ChoiceColor::Green; 2])),
        &[Instruction::SetPermanentGroupBaseStats {
            filters: &[BattlefieldFilter::YOUR_CREATURE],
            exclude_source: false,
            power: Some(HAND_SIZE),
            toughness: Some(HAND_SIZE),
        }],
    )],
    ..CardRules::EMPTY
};
