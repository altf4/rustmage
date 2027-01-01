pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedKinds {
                relation: CastRelation::Opponent,
                kinds: CREATURE_KIND,
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5258), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedKinds {
                relation: CastRelation::Opponent,
                kinds: LAND_KIND,
            },
            &[Instruction::AddMana(ManaProduction::colored(
                ChoiceColor::Black,
                2,
            ))],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::DiscardedExcludingKinds {
                relation: CastRelation::Opponent,
                excluded: CREATURE_KIND | LAND_KIND,
            },
            &[Instruction::draw(1)],
        ),
    ],
    ..CardRules::EMPTY
};
