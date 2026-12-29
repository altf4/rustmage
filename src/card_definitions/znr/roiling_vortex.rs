pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    triggers: &[
        TriggeredAbility::untargeted(
            TriggerCondition::EACH_UPKEEP,
            &[Instruction::damage_players(PlayerSet::Active, 1)],
        ),
        TriggeredAbility::untargeted(
            TriggerCondition::SpellCast {
                relation: CastRelation::Any,
                filter: CastFilter::NoManaSpent,
                ordinal: None,
            },
            &[Instruction::damage_players(PlayerSet::CastingPlayer, 5)],
        ),
    ],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost::mana(ManaCost::with_symbols(0, &[ChoiceColor::Red])),
        &[Instruction::ProhibitLifeGainThisTurn(PlayerSet::Opponent)],
    )],
    ..CardRules::EMPTY
};
