pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::SelfOffspring,
            &[Instruction::create_tokens(Card(5308), 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::OncePerTurn(&TriggerCondition::SelfTargeted {
                relation: CastRelation::You,
                spells_only: false,
            }),
            &[Instruction::grow_group(
                BattlefieldGroup::Creatures(&[CreatureFilter::YOURS.with_subtype("Mouse")]),
                1,
                0,
            )],
        ),
    ],
    deck_limit: None,
    extras: &CardExtras {
        offspring_cost: Some(generic(2)),
        offspring_copy: Some(Card(5308)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
