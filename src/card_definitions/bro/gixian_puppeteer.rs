pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(4, 3),
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::CardDrawn {
                relation: CastRelation::You,
                ordinal: Some(2),
            },
            &[
                Instruction::LoseLife(PlayerSet::Opponent, AmountValue::Fixed(2)),
                Instruction::gain_life(2),
            ],
        ),
        TriggeredAbility {
            condition: TriggerCondition::SelfDies,
            targets: one(TargetRule::OtherThanEventObject {
                base: &TargetRule::Object(ObjectTarget {
                    kinds: CREATURE_KIND,
                    max_mana: 3,
                    ..ObjectTarget::YOUR_GRAVEYARD
                }),
                excluded: None,
            }),
            program: &[Instruction::return_targets(ReturnSpec::OWNER)],
        },
    ],
    ..CardRules::EMPTY
};
