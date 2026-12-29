pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfEnters,
            targets: one(TargetRule::Object(ObjectTarget {
                kinds: CREATURE_KIND,
                max_mana: 3,
                ..ObjectTarget::OPPONENTS
            })),
            program: &[Instruction::ExileUntilSourceLeaves(ExileFollowUp::None)],
        },
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Opponent,
                filter: CastFilter::SubtypeNamedByTemporaryExile("Vampire"),
                ordinal: None,
            },
            &[Instruction::gain_life(2)],
        ),
    ],
    ..CardRules::EMPTY
};
