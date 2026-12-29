// Typed implementation from the pinned Oracle and XMage sources.
pub(in crate::cards) const RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 3),
    keywords: Keywords::MENACE,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::YOUR_CREATURES_COMBAT_DAMAGE_TO_PLAYER_ONCE,
        &[Instruction::create_tokens(Card::from_catalogue_id(5302), 1)],
    )],
    activated: &[ActivatedAbility::untargeted(
        ActivationCost {
            additional: Some(AdditionalCost::sacrifice(SacrificeFilter {
                subtype: Some("Treasure"),
                ..SacrificeFilter::ANY
            })),
            ..ActivationCost::ZERO
        },
        &[Instruction::exile_and_play_this_turn(1)],
    )],
    ..CardRules::EMPTY
};
