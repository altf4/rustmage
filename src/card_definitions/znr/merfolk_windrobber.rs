const OPPONENT_GRAVEYARD: StatValue =
    StatValue::Count(CountFilter::graveyard(CastRelation::Opponent, 0));

pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    keywords: Keywords::FLYING,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::COMBAT_DAMAGE_TO_PLAYER,
        &[Instruction::mill(PlayerSet::DamagedPlayer, 1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::at_least(OPPONENT_GRAVEYARD, 8),
        ..ActivatedAbility::untargeted(
            ActivationCost {
                sacrifice: true,
                ..ActivationCost::ZERO
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
