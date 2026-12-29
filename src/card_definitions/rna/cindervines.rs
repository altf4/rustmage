pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::SpellCast {
            relation: CastRelation::Opponent,
            filter: CastFilter::Noncreature,
            ordinal: None,
        },
        &[Instruction::damage_players(PlayerSet::CastingPlayer, 1)],
    )],
    activated: &[ActivatedAbility::battlefield(
        ActivationCost {
            sacrifice: true,
            ..ActivationCost::mana(generic(1))
        },
        one(TargetRule::ARTIFACT_OR_ENCHANTMENT),
        &[
            Instruction::DESTROY,
            Instruction::damage_players(PlayerSet::TargetController, 2),
        ],
    )],
    ..CardRules::EMPTY
};
