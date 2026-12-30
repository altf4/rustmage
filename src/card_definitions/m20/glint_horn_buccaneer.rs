pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 4),
    keywords: Keywords::HASTE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::Discarded {
            relation: CastRelation::You,
            one_or_more: false,
        },
        &[Instruction::damage_players(PlayerSet::Opponent, 1)],
    )],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::SourceCurrentlyAttacking,
        ..ActivatedAbility::untargeted(
            ActivationCost {
                additional: Some(AdditionalCost::DISCARD),
                ..ActivationCost::mana(ManaCost::with_symbols(1, &[ChoiceColor::Red]))
            },
            &[Instruction::draw(1)],
        )
    }],
    ..CardRules::EMPTY
};
