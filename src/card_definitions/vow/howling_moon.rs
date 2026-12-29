pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::YOUR_BEGINNING_OF_COMBAT,
            targets: one(TargetRule::Union(&[
                TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Wolf"),
                },
                TargetRule::Filtered {
                    base: &TargetRule::your_permanent(0),
                    predicate: &TargetPredicate::Subtype("Werewolf"),
                },
            ])),
            program: &[Instruction::grow(Subject::Targets, 2, 2)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::Any,
                ordinal: Some(2),
            },
            &[Instruction::create_tokens(Card::from_catalogue_id(5412), 1)],
        ),
    ],
    ..CardRules::EMPTY
};
